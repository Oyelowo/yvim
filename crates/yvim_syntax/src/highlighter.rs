use crate::definition::SyntaxDefinition;
use crate::span::HighlightSpan;
use regex::Regex;
use tracing::trace;
use yvim_colors::HighlightGroup;

/// Internal candidate span used while resolving overlaps.
#[derive(Clone, Copy, Debug)]
struct CandidateSpan {
    start: usize,
    end: usize,
    group: HighlightGroup,
    priority: i32,
}

impl CandidateSpan {
    fn new(start: usize, end: usize, group: HighlightGroup, priority: i32) -> Self {
        Self {
            start,
            end,
            group,
            priority,
        }
    }
}

/// Regex-based syntax highlighter.
#[derive(Clone, Debug)]
pub struct SyntaxHighlighter {
    definition: SyntaxDefinition,
}

impl SyntaxHighlighter {
    /// Create a new highlighter from a syntax definition.
    ///
    /// Patterns are sorted by priority so that higher-priority patterns win
    /// overlapping matches.  The supplied definition is cloned.
    #[must_use]
    pub fn new(definition: SyntaxDefinition) -> Self {
        let mut definition = definition;
        definition
            .patterns
            .sort_by_key(|b| std::cmp::Reverse(b.priority));
        Self { definition }
    }

    /// Highlight all lines of source text.
    pub fn highlight(&self, source: &str) -> Vec<HighlightSpan> {
        trace!("highlighting {} bytes", source.len());
        let lines: Vec<&str> = source.split('\n').collect();
        let line_offsets = compute_line_offsets(&lines);
        let regions = self.compute_regions(source, &line_offsets, &lines);
        let candidates = self.collect_candidates(&lines, &line_offsets, &regions, 0, lines.len());
        resolve_spans(candidates)
    }

    /// Incrementally re-highlight after an edit.
    ///
    /// Re-highlights the changed line plus `context` lines on each side.  If
    /// the changed line falls inside a multiline region (for example a block
    /// comment or multiline string), the invalidated range is extended back to
    /// the line where that region started, so the caller can replace all
    /// affected spans from the region start.
    pub fn highlight_incremental(
        &self,
        source: &str,
        changed_line: usize,
        context: usize,
    ) -> Vec<HighlightSpan> {
        trace!("incremental highlight around line {}", changed_line);
        let lines: Vec<&str> = source.split('\n').collect();
        let line_offsets = compute_line_offsets(&lines);
        let regions = self.compute_regions(source, &line_offsets, &lines);

        let changed_offset = line_offsets
            .get(changed_line)
            .copied()
            .unwrap_or(source.len());

        let region_start_line = regions
            .iter()
            .filter(|r| r.start <= changed_offset && r.end > changed_offset)
            .map(|r| offset_to_line(&line_offsets, r.start))
            .min()
            .unwrap_or(changed_line);

        let region_end_line = regions
            .iter()
            .filter(|r| r.start <= changed_offset && r.end > changed_offset)
            .map(|r| offset_to_line(&line_offsets, r.end.saturating_sub(1)))
            .max()
            .unwrap_or(changed_line);

        let start_line = region_start_line.saturating_sub(context);
        let end_line = (region_end_line.max(changed_line) + context + 1).min(lines.len());

        let candidates =
            self.collect_candidates(&lines, &line_offsets, &regions, start_line, end_line);
        resolve_spans(candidates)
    }

    /// Compute all multiline region intervals for the source.
    fn compute_regions(
        &self,
        source: &str,
        line_offsets: &[usize],
        lines: &[&str],
    ) -> Vec<RegionInterval> {
        let mut regions = Vec::new();

        for pattern in &self.definition.patterns {
            if !pattern.is_region() {
                continue;
            }

            let start_re = match Regex::new(pattern.region_start.as_ref().unwrap()) {
                Ok(re) => re,
                Err(_) => continue,
            };
            let end_re = match Regex::new(pattern.region_end.as_ref().unwrap()) {
                Ok(re) => re,
                Err(_) => continue,
            };

            let mut open_start: Option<usize> = None;

            for (line_idx, line) in lines.iter().enumerate() {
                let line_offset = line_offsets[line_idx];
                let mut pos = 0;

                loop {
                    if let Some(start) = open_start {
                        if let Some(m) = end_re.find_at(line, pos) {
                            let end_offset = line_offset + m.end();
                            regions.push(RegionInterval {
                                start,
                                end: end_offset,
                                group: pattern.group,
                                priority: pattern.priority,
                            });
                            open_start = None;
                            pos = m.end();
                        } else {
                            break;
                        }
                    } else if let Some(m) = start_re.find_at(line, pos) {
                        open_start = Some(line_offset + m.start());
                        pos = m.end();
                    } else {
                        break;
                    }
                }
            }

            if let Some(start) = open_start {
                regions.push(RegionInterval {
                    start,
                    end: source.len(),
                    group: pattern.group,
                    priority: pattern.priority,
                });
            }
        }

        regions.sort_by_key(|r| r.start);
        regions
    }

    /// Collect candidate spans for lines `[start_line, end_line)`.
    fn collect_candidates(
        &self,
        lines: &[&str],
        line_offsets: &[usize],
        regions: &[RegionInterval],
        start_line: usize,
        end_line: usize,
    ) -> Vec<CandidateSpan> {
        let mut candidates = Vec::new();

        for line_idx in start_line..end_line.min(lines.len()) {
            let line = lines[line_idx];
            let line_start = line_offsets[line_idx];
            let line_end = line_start + line.len();

            // Region spans that intersect this line.
            for region in regions {
                if region.start >= line_end || region.end <= line_start {
                    continue;
                }
                candidates.push(CandidateSpan::new(
                    region.start.max(line_start),
                    region.end.min(line_end),
                    region.group,
                    region.priority,
                ));
            }

            // Inline regex matches.
            for pattern in &self.definition.patterns {
                if pattern.is_region() {
                    continue;
                }
                for mat in pattern.regex.find_iter(line) {
                    candidates.push(CandidateSpan::new(
                        line_start + mat.start(),
                        line_start + mat.end(),
                        pattern.group,
                        pattern.priority,
                    ));
                }
            }
        }

        candidates
    }
}

/// A multiline region interval.
#[derive(Clone, Copy, Debug)]
struct RegionInterval {
    start: usize,
    end: usize,
    group: HighlightGroup,
    priority: i32,
}

fn compute_line_offsets(lines: &[&str]) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(lines.len());
    let mut offset = 0;
    for line in lines {
        offsets.push(offset);
        offset += line.len() + 1;
    }
    offsets
}

fn offset_to_line(line_offsets: &[usize], offset: usize) -> usize {
    match line_offsets.binary_search(&offset) {
        Ok(idx) => idx,
        Err(0) => 0,
        Err(idx) => idx.saturating_sub(1),
    }
}

/// Resolve overlapping candidate spans by priority.
///
/// Higher priority spans win.  When priorities are equal, the span that was
/// added first (i.e. appears earlier in the input) wins.  The returned spans
/// are sorted by start offset.
fn resolve_spans(mut candidates: Vec<CandidateSpan>) -> Vec<HighlightSpan> {
    candidates.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| a.start.cmp(&b.start))
            .then_with(|| a.end.cmp(&b.end).reverse())
    });

    let mut result: Vec<HighlightSpan> = Vec::new();
    for cand in candidates {
        let overlaps = result
            .iter()
            .any(|s: &HighlightSpan| s.start < cand.end && s.end > cand.start);
        if !overlaps {
            result.push(HighlightSpan::new(cand.start, cand.end, cand.group));
        }
    }

    result.sort_by_key(|s| s.start);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::SyntaxPattern;
    use yvim_colors::HighlightGroup;

    fn make_block_comment_def() -> SyntaxDefinition {
        let mut def = SyntaxDefinition::new("test");
        def.add_pattern(
            SyntaxPattern::new_region(r"/\*", r"\*/", HighlightGroup::Comment, 10).unwrap(),
        );
        def.add_pattern(SyntaxPattern::new(r"\bfn\b", HighlightGroup::Keyword, 1).unwrap());
        def
    }

    #[test]
    fn highlight_simple() {
        let mut def = SyntaxDefinition::new("test");
        def.add_pattern(SyntaxPattern::new(r"\bfn\b", HighlightGroup::Keyword, 1).unwrap());
        let highlighter = SyntaxHighlighter::new(def);
        let spans = highlighter.highlight("fn main() {}");
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].start, 0);
        assert_eq!(spans[0].end, 2);
        assert_eq!(spans[0].group, HighlightGroup::Keyword);
    }

    #[test]
    fn highlight_incremental_context() {
        let mut def = SyntaxDefinition::new("test");
        def.add_pattern(SyntaxPattern::new(r"\bfn\b", HighlightGroup::Keyword, 1).unwrap());
        let highlighter = SyntaxHighlighter::new(def);
        let source = "line1\nfn foo()\nline3\nline4\nline5";
        let spans = highlighter.highlight_incremental(source, 1, 1);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].start, 6); // offset of line 1 (5 + \n)
    }

    #[test]
    fn overlap_priority() {
        let mut def = SyntaxDefinition::new("test");
        def.add_pattern(SyntaxPattern::new(r"foo", HighlightGroup::Keyword, 1).unwrap());
        def.add_pattern(SyntaxPattern::new(r"foobar", HighlightGroup::Function, 2).unwrap());
        let highlighter = SyntaxHighlighter::new(def);
        let spans = highlighter.highlight("foobar");
        // Higher priority pattern should win
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].group, HighlightGroup::Function);
    }

    #[test]
    fn region_spans_lines() {
        let highlighter = SyntaxHighlighter::new(make_block_comment_def());
        let source = "fn a();\n/* multi\nline\ncomment */\nfn b();";
        let spans = highlighter.highlight(source);

        let comment_spans: Vec<_> = spans
            .iter()
            .filter(|s| s.group == HighlightGroup::Comment)
            .collect();
        assert_eq!(comment_spans.len(), 3);
        assert_eq!(comment_spans[0].start, 8);
        assert_eq!(comment_spans[2].end, 32);
    }

    #[test]
    fn region_covers_keywords_inside() {
        let highlighter = SyntaxHighlighter::new(make_block_comment_def());
        let source = "/* fn foo bar */";
        let spans = highlighter.highlight(source);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].group, HighlightGroup::Comment);
        assert_eq!(spans[0].start, 0);
        assert_eq!(spans[0].end, source.len());
    }

    #[test]
    fn region_unclosed_extends_to_eof() {
        let highlighter = SyntaxHighlighter::new(make_block_comment_def());
        let source = "fn a();\n/* unclosed\ncomment";
        let spans = highlighter.highlight(source);
        let last = spans.last().unwrap();
        assert_eq!(last.group, HighlightGroup::Comment);
        assert_eq!(last.end, source.len());
    }

    #[test]
    fn incremental_extends_to_region_start() {
        let highlighter = SyntaxHighlighter::new(make_block_comment_def());
        let source = "line0\n/* block\nline2\ncomment */\nline4";
        // Edit on line 2, inside the block comment.
        let spans = highlighter.highlight_incremental(source, 2, 0);
        let comment_spans: Vec<_> = spans
            .iter()
            .filter(|s| s.group == HighlightGroup::Comment)
            .collect();
        assert!(!comment_spans.is_empty());
        // The first returned span should start on line 1, not line 2.
        let first_comment = comment_spans[0];
        assert_eq!(first_comment.start, 6);
    }
}
