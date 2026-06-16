use yvim_git::{DiffHunk, Status};

use crate::sign::{GitSign, SignType};

/// Intermediate representation of a sign-producing hunk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignHunk {
    /// Starting line in the new file.
    pub start: usize,
    /// Number of lines affected.
    pub len: usize,
    /// Sign classification.
    pub sign_type: SignType,
}

/// Convert raw diff hunks into line-level signs.
pub fn hunks_to_signs(hunks: &[DiffHunk]) -> Vec<GitSign> {
    let mut signs = Vec::new();
    for hunk in hunks {
        signs.extend(hunk_to_signs(hunk));
    }
    signs
}

fn hunk_to_signs(hunk: &DiffHunk) -> Vec<GitSign> {
    let mut has_old = false;
    let mut has_new = false;
    for line in &hunk.lines {
        if line.starts_with('-') {
            has_old = true;
        } else if line.starts_with('+') {
            has_new = true;
        }
    }
    let mut signs = Vec::new();
    if has_old && !has_new {
        // Pure deletion.
        // A `new_start` of 0 indicates a fully-deleted file; treat it the same
        // as deleting the first line so the sign lands on a valid one-based line.
        let sign_type = if hunk.new_start <= 1 {
            SignType::TopDelete
        } else {
            SignType::Delete
        };
        signs.push(GitSign {
            line: hunk.new_start.max(1),
            sign_type,
            priority: 10,
        });
    } else if has_new && !has_old {
        // Pure addition.
        for offset in 0..hunk.new_len {
            let line = hunk.new_start + offset;
            signs.push(GitSign {
                line,
                sign_type: SignType::Add,
                priority: 5,
            });
        }
    } else if has_old && has_new {
        // Mixed change: classify each added line individually; unchanged lines
        // in the hunk are not signed.
        let mut line = hunk.new_start;
        for diff_line in &hunk.lines {
            if diff_line.starts_with('+') {
                signs.push(GitSign {
                    line,
                    sign_type: SignType::Change,
                    priority: 5,
                });
                line += 1;
            } else if diff_line.starts_with(' ') {
                line += 1;
            }
            // Deletion lines do not advance the new-file line counter.
        }
    }
    signs
}

/// Derive signs from a file status when there is no diff (e.g. untracked).
pub fn status_to_signs(status: Status, line_count: usize) -> Vec<GitSign> {
    match status {
        Status::Untracked => (1..=line_count)
            .map(|line| GitSign {
                line,
                sign_type: SignType::Untracked,
                priority: 1,
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};

    fn hunk(
        old_start: usize,
        old_len: usize,
        new_start: usize,
        new_len: usize,
        lines: Vec<&str>,
    ) -> DiffHunk {
        DiffHunk {
            old_start,
            old_len,
            new_start,
            new_len,
            lines: lines.into_iter().map(String::from).collect(),
        }
    }

    #[test]
    fn test_hunks_to_signs_empty() {
        assert!(hunks_to_signs(&[]).is_empty());
    }

    #[test]
    fn test_hunks_to_signs_context_only_hunk() {
        let hunk = hunk(1, 3, 1, 3, vec![" same1", " same2", " same3"]);
        assert!(hunks_to_signs(&[hunk]).is_empty());
    }

    #[test]
    fn test_hunks_to_signs_unprefixed_lines() {
        // Lines that do not start with +/-/space are ignored.
        let hunk = hunk(1, 0, 1, 0, vec!["foo", "bar"]);
        assert!(hunks_to_signs(&[hunk]).is_empty());
    }

    #[test]
    fn test_hunks_to_signs_add() {
        let hunk = hunk(1, 0, 1, 2, vec!["+line1", "+line2"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 2);
        assert_eq!(signs[0].sign_type, SignType::Add);
        assert_eq!(signs[0].line, 1);
    }

    #[test]
    fn test_hunks_to_signs_add_multiple_lines() {
        let hunk = hunk(3, 0, 3, 4, vec!["+a", "+b", "+c", "+d"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 4);
        assert!(
            signs.iter().enumerate().all(|(i, s)| {
                s.sign_type == SignType::Add && s.line == 3 + i && s.priority == 5
            })
        );
    }

    #[test]
    fn test_hunks_to_signs_add_zero_len() {
        let hunk = hunk(1, 0, 1, 0, vec![]);
        assert!(hunks_to_signs(&[hunk]).is_empty());
    }

    #[test]
    fn test_hunks_to_signs_delete() {
        let hunk = hunk(5, 3, 5, 0, vec!["-old1", "-old2", "-old3"]);
        let signs = hunks_to_signs(&[hunk]);
        assert!(signs.iter().any(|s| s.sign_type == SignType::Delete));
        assert_eq!(
            signs
                .iter()
                .find(|s| s.sign_type == SignType::Delete)
                .unwrap()
                .line,
            5
        );
    }

    #[test]
    fn test_hunks_to_signs_delete_not_top() {
        let hunk = hunk(5, 3, 8, 0, vec!["-old1", "-old2", "-old3"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 1);
        assert_eq!(signs[0].sign_type, SignType::Delete);
        assert_eq!(signs[0].line, 8);
        assert_eq!(signs[0].priority, 10);
    }

    #[test]
    fn test_hunks_to_signs_top_delete() {
        let hunk = hunk(1, 2, 1, 0, vec!["-old1", "-old2"]);
        let signs = hunks_to_signs(&[hunk]);
        assert!(signs.iter().any(|s| s.sign_type == SignType::TopDelete));
    }

    #[test]
    fn test_hunks_to_signs_deleted_file() {
        // A fully deleted file has new_start == 0 in the diff hunk.
        let hunk = hunk(1, 3, 0, 0, vec!["-old1", "-old2", "-old3"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 1);
        assert_eq!(signs[0].sign_type, SignType::TopDelete);
        assert_eq!(signs[0].line, 1);
        assert_eq!(signs[0].priority, 10);
    }

    #[test]
    fn test_hunks_to_signs_mixed_change() {
        let hunk = hunk(2, 2, 2, 2, vec!["-old", "+new", " same", "+another"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 2);
        assert!(signs.iter().all(|s| s.sign_type == SignType::Change));
        assert!(signs.iter().any(|s| s.line == 2));
        assert!(signs.iter().any(|s| s.line == 4));
    }

    #[test]
    fn test_hunks_to_signs_mixed_with_deletion_context() {
        let hunk = hunk(2, 3, 2, 3, vec!["-old", " same", "+new1", "+new2", "-gone"]);
        let signs = hunks_to_signs(&[hunk]);
        assert_eq!(signs.len(), 2);
        assert!(
            signs
                .iter()
                .any(|s| s.line == 3 && s.sign_type == SignType::Change)
        );
        assert!(
            signs
                .iter()
                .any(|s| s.line == 4 && s.sign_type == SignType::Change)
        );
    }

    #[test]
    fn test_hunks_to_signs_multiple_hunks_preserve_order() {
        let h1 = hunk(1, 0, 1, 1, vec!["+a"]);
        let h2 = hunk(5, 1, 5, 0, vec!["-b"]);
        let signs = hunks_to_signs(&[h1, h2]);
        assert_eq!(signs.len(), 2);
        assert_eq!(signs[0].sign_type, SignType::Add);
        assert_eq!(signs[0].line, 1);
        assert_eq!(signs[1].sign_type, SignType::Delete);
        assert_eq!(signs[1].line, 5);
    }

    #[test]
    fn test_status_to_signs_untracked() {
        let signs = status_to_signs(Status::Untracked, 3);
        assert_eq!(signs.len(), 3);
        assert!(signs.iter().all(|s| s.sign_type == SignType::Untracked));
    }

    #[test]
    fn test_status_to_signs_untracked_zero_lines() {
        assert!(status_to_signs(Status::Untracked, 0).is_empty());
    }

    #[test]
    fn test_status_to_signs_untracked_lines_numbered() {
        let signs = status_to_signs(Status::Untracked, 5);
        assert_eq!(signs.len(), 5);
        assert!(signs.iter().enumerate().all(|(i, s)| {
            s.line == i + 1 && s.sign_type == SignType::Untracked && s.priority == 1
        }));
    }

    #[test]
    fn test_status_to_signs_non_untracked_empty() {
        for status in [
            Status::Modified,
            Status::Staged,
            Status::Renamed,
            Status::Deleted,
            Status::Ignored,
        ] {
            assert!(
                status_to_signs(status, 5).is_empty(),
                "expected empty signs for {status:?}"
            );
        }
    }

    // Property: pure additions produce exactly one Add sign per added line,
    // numbered contiguously from new_start, all with priority 5.
    #[test]
    fn prop_pure_addition() {
        fn prop(new_start: usize, new_len: usize) -> TestResult {
            let new_start = new_start % 100 + 1;
            let new_len = new_len % 50;
            if new_len == 0 {
                return TestResult::discard();
            }
            let lines: Vec<String> = (0..new_len).map(|i| format!("+line{i}")).collect();
            let hunk = DiffHunk {
                old_start: new_start,
                old_len: 0,
                new_start,
                new_len,
                lines,
            };
            let signs = hunks_to_signs(&[hunk]);
            TestResult::from_bool(
                signs.len() == new_len
                    && signs.iter().enumerate().all(|(i, s)| {
                        s.sign_type == SignType::Add && s.line == new_start + i && s.priority == 5
                    }),
            )
        }
        quickcheck(prop as fn(usize, usize) -> TestResult);
    }

    // Property: pure deletions produce exactly one sign at a valid one-based
    // line, using TopDelete when the deleted region starts the file.
    #[test]
    fn prop_pure_deletion() {
        fn prop(new_start: usize) -> TestResult {
            let old_start = new_start.max(1);
            let hunk = DiffHunk {
                old_start,
                old_len: 3,
                new_start,
                new_len: 0,
                lines: vec!["-a".into(), "-b".into(), "-c".into()],
            };
            let signs = hunks_to_signs(&[hunk]);
            let expected_type = if new_start <= 1 {
                SignType::TopDelete
            } else {
                SignType::Delete
            };
            TestResult::from_bool(
                signs.len() == 1
                    && signs[0].sign_type == expected_type
                    && signs[0].line == new_start.max(1)
                    && signs[0].priority == 10,
            )
        }
        quickcheck(prop as fn(usize) -> TestResult);
    }

    // Property: mixed-change hunks produce exactly one Change sign for every
    // '+' line, with correct line numbers and priority 5.
    #[test]
    fn prop_mixed_change() {
        fn prop(new_start: usize, ops: Vec<u8>) -> TestResult {
            let new_start = new_start % 100 + 1;
            let mut lines = Vec::with_capacity(ops.len());
            let mut expected = Vec::new();
            let mut line = new_start;
            let mut has_plus = false;
            let mut has_minus = false;
            for op in ops {
                match op % 3 {
                    0 => {
                        lines.push(format!("+add{line}"));
                        expected.push(GitSign {
                            line,
                            sign_type: SignType::Change,
                            priority: 5,
                        });
                        line += 1;
                        has_plus = true;
                    }
                    1 => {
                        lines.push(format!(" ctx{line}"));
                        line += 1;
                    }
                    _ => {
                        lines.push("-del".into());
                        has_minus = true;
                    }
                }
            }
            if !has_plus || !has_minus {
                return TestResult::discard();
            }
            let hunk = DiffHunk {
                old_start: new_start,
                old_len: lines.len(),
                new_start,
                new_len: line - new_start,
                lines,
            };
            let signs = hunks_to_signs(&[hunk]);
            TestResult::from_bool(signs == expected)
        }
        quickcheck(prop as fn(usize, Vec<u8>) -> TestResult);
    }

    // Property: status_to_signs for untracked files produces line_count signs
    // numbered 1..=line_count.
    #[test]
    fn prop_status_to_signs_untracked() {
        fn prop(line_count: usize) -> bool {
            let line_count = line_count % 500;
            let signs = status_to_signs(Status::Untracked, line_count);
            signs.len() == line_count
                && signs.iter().enumerate().all(|(i, s)| {
                    s.line == i + 1 && s.sign_type == SignType::Untracked && s.priority == 1
                })
        }
        quickcheck(prop as fn(usize) -> bool);
    }
}
