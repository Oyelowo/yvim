#[cfg(test)]
mod search_tests {
    use super::super::*;
    use crate::pattern::byte_to_char;
    use quickcheck::quickcheck;

    #[test]
    fn test_search() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            regex: false,
            ..SearchPattern::new("world")
        });
        let m = s.search_forward("hello world", 0).unwrap();
        assert_eq!(m.start, 6);
    }

    #[test]
    fn test_sub_global() {
        let sub = SubstituteState {
            pattern: "foo".into(),
            replacement: "bar".into(),
            flags: SubstituteFlags::GLOBAL,
            count: None,
        };
        let (r, c) = sub.substitute("foo foo");
        assert_eq!(r, "bar bar");
        assert_eq!(c, 2);
    }

    #[test]
    fn test_search_pattern_regex_literal() {
        let mut pat = SearchPattern::new("hello.world");
        pat.regex = false;
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("hello.world"));
        assert!(!re.is_match("helloXworld"));
    }

    #[test]
    fn test_search_pattern_regex_enabled() {
        let pat = SearchPattern::new("h.llo");
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("hello"));
        assert!(re.is_match("hxllo"));
    }

    #[test]
    fn test_search_pattern_whole_word() {
        let mut pat = SearchPattern::new("foo");
        pat.whole_word = true;
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("foo bar"));
        assert!(!re.is_match("foobar"));
    }

    #[test]
    fn test_search_pattern_case_sensitive() {
        let mut pat = SearchPattern::new("Hello");
        pat.case_sensitive = true;
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("Hello"));
        assert!(!re.is_match("hello"));
    }

    #[test]
    fn test_search_pattern_case_insensitive() {
        let mut pat = SearchPattern::new("hello");
        pat.case_sensitive = false;
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("HELLO"));
        assert!(re.is_match("Hello"));
    }

    #[test]
    fn test_search_pattern_whole_word_with_regex() {
        let pat = SearchPattern {
            pattern: "foo.*bar".into(),
            whole_word: true,
            regex: true,
            ..Default::default()
        };
        let re = pat.to_regex().unwrap();
        // Should not double-escape the regex
        assert!(re.is_match("foo123bar"));
    }

    #[test]
    fn test_search_direction_reverse() {
        assert_eq!(
            SearchDirection::Forward.reverse(),
            SearchDirection::Backward
        );
        assert_eq!(
            SearchDirection::Backward.reverse(),
            SearchDirection::Forward
        );
    }

    #[test]
    fn test_search_state_next_forward() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("world"));
        let m = s.next("hello world world", 0).unwrap();
        assert_eq!(m.start, 6);
    }

    #[test]
    fn test_search_state_next_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("hello"));
        s.wrapscan = true;
        let m = s.next("hello world", 5).unwrap();
        assert_eq!(m.start, 0); // wraps to beginning
    }

    #[test]
    fn test_search_state_next_no_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("hello"));
        s.wrapscan = false;
        let m = s.next("hello world", 5);
        assert!(m.is_none());
    }

    #[test]
    fn test_search_state_prev() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("world"));
        let m = s.prev("hello world world", 15).unwrap();
        assert_eq!(m.start, 12);
    }

    #[test]
    fn test_search_state_find_all() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("o"));
        let matches = s.find_all("foo bar boo");
        assert_eq!(matches.len(), 4);
    }

    #[test]
    fn test_search_state_history() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("first"));
        s.set_pattern(SearchPattern::new("second"));
        s.set_pattern(SearchPattern::new("third"));
        assert_eq!(s.history.len(), 3);
        assert_eq!(s.history[0].pattern, "first");
    }

    #[test]
    fn test_search_state_history_dedup() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("same"));
        s.set_pattern(SearchPattern::new("same"));
        assert_eq!(s.history.len(), 1);
    }

    #[test]
    fn test_search_state_history_limit() {
        let mut s = SearchState::new();
        for i in 0..105 {
            s.set_pattern(SearchPattern::new(format!("pat{}", i)));
        }
        assert_eq!(s.history.len(), 100);
    }

    #[test]
    fn test_search_state_history_nav() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("a"));
        s.set_pattern(SearchPattern::new("b"));
        s.set_pattern(SearchPattern::new("c"));
        assert_eq!(s.history_prev().unwrap().pattern, "c");
        assert_eq!(s.history_prev().unwrap().pattern, "b");
        assert_eq!(s.history_next().unwrap().pattern, "c");
    }

    #[test]
    fn test_search_state_word_search_smartcase() {
        let mut s = SearchState::new();
        s.smartcase = true;
        s.set_word_search("Hello", true);
        assert!(s.pattern.case_sensitive);
    }

    #[test]
    fn test_search_state_word_search_lowercase() {
        let mut s = SearchState::new();
        s.smartcase = true;
        s.set_word_search("hello", true);
        assert!(!s.pattern.case_sensitive);
    }

    #[test]
    fn test_word_under_cursor() {
        let s = SearchState::new();
        let matches = s.word_under_cursor("foo bar foo baz", "foo");
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_clear_highlight() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("test"));
        s.current_matches = vec![SearchMatch { start: 0, end: 4 }];
        s.active_match = Some(0);
        s.clear_highlight();
        assert!(s.current_matches.is_empty());
        assert!(s.active_match.is_none());
    }

    #[test]
    fn test_substitute_parse() {
        let sub = SubstituteState::parse("s/foo/bar/g").unwrap();
        assert_eq!(sub.pattern, "foo");
        assert_eq!(sub.replacement, "bar");
        assert!(sub.flags.contains(SubstituteFlags::GLOBAL));
    }

    #[test]
    fn test_substitute_parse_flags() {
        let sub = SubstituteState::parse("s/old/new/gci").unwrap();
        assert!(sub.flags.contains(SubstituteFlags::GLOBAL));
        assert!(sub.flags.contains(SubstituteFlags::CONFIRM));
        assert!(sub.flags.contains(SubstituteFlags::IGNORE_CASE));
    }

    #[test]
    fn test_substitute_parse_no_flags() {
        let sub = SubstituteState::parse("s/a/b").unwrap();
        assert_eq!(sub.flags, SubstituteFlags::empty());
    }

    #[test]
    fn test_substitute_parse_invalid() {
        assert!(SubstituteState::parse("not_a_sub").is_none());
        assert!(SubstituteState::parse("s").is_none());
    }

    #[test]
    fn test_substitute_single() {
        let sub = SubstituteState {
            pattern: "foo".into(),
            replacement: "bar".into(),
            flags: SubstituteFlags::empty(),
            count: None,
        };
        let (r, c) = sub.substitute("foo foo foo");
        assert_eq!(r, "bar foo foo");
        assert_eq!(c, 1);
    }

    #[test]
    fn test_substitute_no_match() {
        let sub = SubstituteState {
            pattern: "xyz".into(),
            replacement: "abc".into(),
            flags: SubstituteFlags::GLOBAL,
            count: None,
        };
        let (r, c) = sub.substitute("hello world");
        assert_eq!(r, "hello world");
        assert_eq!(c, 0);
    }

    #[test]
    fn test_substitute_ignore_case() {
        let sub = SubstituteState {
            pattern: "FOO".into(),
            replacement: "bar".into(),
            flags: SubstituteFlags::IGNORE_CASE,
            count: None,
        };
        let (r, c) = sub.substitute("foo FOO");
        assert_eq!(r, "bar FOO"); // single replacement, first match only
        assert_eq!(c, 1);
    }

    #[test]
    fn test_search_offset_variants() {
        let o1 = SearchOffset::Lines(3);
        let o2 = SearchOffset::Start;
        let o3 = SearchOffset::EndChars(5);
        assert_ne!(o1, o2);
        assert_ne!(o2, o3);
    }

    #[test]
    fn test_search_match_display() {
        let m = SearchMatch { start: 5, end: 10 };
        assert_eq!(format!("{:?}", m), "SearchMatch { start: 5, end: 10 }");
    }

    // --- Edge-case tests ---

    #[test]
    fn test_search_empty_text() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("foo"));
        assert!(s.search_forward("", 0).is_none());
        assert!(s.next("", 0).is_none());
        assert!(s.find_all("").is_empty());
    }

    #[test]
    fn test_search_single_line() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("x"));
        let m = s.search_forward("x", 0).unwrap();
        assert_eq!(m.start, 0);
        assert_eq!(m.end, 1);
    }

    #[test]
    fn test_search_multibyte_chars() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("β"));
        let m = s.search_forward("αβγ δβ", 0).unwrap();
        assert_eq!(m.start, 1);
        let all = s.find_all("αβγ δβ");
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].start, 5);
    }

    #[test]
    fn test_search_repeated_next_prev() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("a"));
        let text = "a a a";
        let m1 = s.next(text, 0).unwrap();
        assert_eq!(m1.start, 2);
        let m2 = s.next(text, m1.start).unwrap();
        assert_eq!(m2.start, 4);
        let m3 = s.next(text, m2.start).unwrap();
        assert_eq!(m3.start, 0); // wrapscan
        let m2_again = s.prev(text, m3.start).unwrap();
        assert_eq!(m2_again.start, 4); // wrap backward
    }

    #[test]
    fn test_search_backward_from_middle() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("foo"));
        // Strictly before the second occurrence.
        let m = s.search_backward("foo bar foo", 8).unwrap();
        assert_eq!(m.start, 0);
        // From after the second occurrence returns it.
        let m2 = s.search_backward("foo bar foo", 10).unwrap();
        assert_eq!(m2.start, 8);
    }

    #[test]
    fn test_search_next_backward_direction() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            direction: SearchDirection::Backward,
            ..SearchPattern::new("foo")
        });
        let m = s.next("foo bar foo", 0).unwrap();
        assert_eq!(m.start, 8);
    }

    #[test]
    fn test_search_prev_backward_direction() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            direction: SearchDirection::Backward,
            ..SearchPattern::new("foo")
        });
        let m = s.prev("foo bar foo", 10).unwrap();
        assert_eq!(m.start, 0);
    }

    #[test]
    fn test_word_search_no_boundary_regex_escape() {
        let mut s = SearchState::new();
        s.set_word_search_no_boundary("a.b");
        assert!(!s.pattern.regex);
        let re = s.cached_regex.unwrap();
        assert!(re.is_match("a.b"));
        assert!(!re.is_match("aXb"));
    }

    #[test]
    fn test_whole_word_with_regex_specials() {
        let mut pat = SearchPattern::new("a.b");
        pat.regex = false;
        pat.whole_word = true;
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("a.b c"));
        assert!(!re.is_match("a.bc"));
    }

    #[test]
    fn test_substitute_alternate_delimiter() {
        let sub = SubstituteState::parse("s#foo#bar#g").unwrap();
        assert_eq!(sub.pattern, "foo");
        assert_eq!(sub.replacement, "bar");
        assert!(sub.flags.contains(SubstituteFlags::GLOBAL));
    }

    #[test]
    fn test_substitute_empty_pattern() {
        let sub = SubstituteState::parse("s//x/").unwrap();
        let (r, c) = sub.substitute("abc");
        assert_eq!(r, "xabc");
        assert_eq!(c, 1);
    }

    #[test]
    fn test_history_navigation_boundaries() {
        let mut s = SearchState::new();
        assert!(s.history_prev().is_none());
        assert!(s.history_next().is_none());
        s.set_pattern(SearchPattern::new("only"));
        assert_eq!(s.history_prev().unwrap().pattern, "only");
        assert!(s.history_next().is_none());
    }

    // --- Pattern option tests ---

    #[test]
    fn test_search_pattern_default() {
        let pat = SearchPattern::default();
        assert!(pat.pattern.is_empty());
        assert_eq!(pat.direction, SearchDirection::Forward);
        assert!(!pat.case_sensitive);
        assert!(pat.regex);
        assert!(!pat.whole_word);
    }

    #[test]
    fn test_search_pattern_new_string() {
        let pat = SearchPattern::new("foo".to_string());
        assert_eq!(pat.pattern, "foo");
    }

    #[test]
    fn test_search_pattern_to_regex_invalid() {
        let pat = SearchPattern {
            pattern: "[invalid".into(),
            regex: true,
            ..Default::default()
        };
        assert!(pat.to_regex().is_err());
    }

    #[test]
    fn test_search_pattern_empty() {
        let pat = SearchPattern::new("");
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("anything"));
    }

    #[test]
    fn test_search_pattern_default_case_insensitive_uppercase() {
        let pat = SearchPattern::new("HELLO");
        let re = pat.to_regex().unwrap();
        assert!(re.is_match("hello"));
    }

    // --- Byte-to-char helper tests ---

    #[test]
    fn test_byte_to_char_empty() {
        assert_eq!(byte_to_char("", 0), 0);
        assert_eq!(byte_to_char("", 100), 0);
    }

    #[test]
    fn test_byte_to_char_multibyte() {
        let text = "αβγ";
        assert_eq!(byte_to_char(text, 0), 0);
        assert_eq!(byte_to_char(text, 2), 1);
        assert_eq!(byte_to_char(text, 4), 2);
        assert_eq!(byte_to_char(text, 6), 3);
        assert_eq!(byte_to_char(text, 100), 3);
    }

    // --- SearchState edge and invariant tests ---

    #[test]
    fn test_search_state_defaults() {
        let s = SearchState::new();
        assert!(s.wrapscan);
        assert!(s.incsearch);
        assert!(s.hlsearch);
        assert!(s.smartcase);
        assert!(s.ignorecase);
        assert!(s.history.is_empty());
        assert!(s.current_matches.is_empty());
    }

    #[test]
    fn test_search_state_invalid_regex_cached_none() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            pattern: "[bad".into(),
            regex: true,
            ..Default::default()
        });
        assert!(s.cached_regex.is_none());
        assert!(s.search_forward("abc", 0).is_none());
        assert!(s.find_all("abc").is_empty());
    }

    #[test]
    fn test_set_pattern_resets_history_index() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("a"));
        s.set_pattern(SearchPattern::new("b"));
        s.history_prev();
        s.history_prev();
        assert_eq!(s.history_index, Some(0));
        s.set_pattern(SearchPattern::new("c"));
        assert_eq!(s.history_index, None);
    }

    #[test]
    fn test_set_pattern_clears_current_matches() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("x"));
        s.current_matches = vec![SearchMatch { start: 0, end: 1 }];
        s.active_match = Some(0);
        s.set_pattern(SearchPattern::new("y"));
        assert!(s.current_matches.is_empty());
        assert!(s.active_match.is_none());
    }

    #[test]
    fn test_history_dedup_same_string_different_flags() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            case_sensitive: false,
            ..SearchPattern::new("foo")
        });
        s.set_pattern(SearchPattern {
            case_sensitive: true,
            ..SearchPattern::new("foo")
        });
        // Only the pattern string is checked, so still one history entry.
        assert_eq!(s.history.len(), 1);
    }

    #[test]
    fn test_history_exact_limit() {
        let mut s = SearchState::new();
        for i in 0..100 {
            s.set_pattern(SearchPattern::new(format!("pat{}", i)));
        }
        assert_eq!(s.history.len(), 100);
        assert_eq!(s.history[0].pattern, "pat0");
        s.set_pattern(SearchPattern::new("pat100"));
        assert_eq!(s.history.len(), 100);
        assert_eq!(s.history[0].pattern, "pat1");
    }

    #[test]
    fn test_history_prev_at_zero_stays_zero() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("a"));
        s.set_pattern(SearchPattern::new("b"));
        s.history_prev().unwrap(); // b
        s.history_prev().unwrap(); // a
        assert_eq!(s.history_prev().unwrap().pattern, "a");
    }

    #[test]
    fn test_search_forward_beyond_text() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("x"));
        assert!(s.search_forward("abc", 100).is_none());
    }

    #[test]
    fn test_search_backward_from_zero() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("x"));
        assert!(s.search_backward("abc", 0).is_none());
    }

    #[test]
    fn test_search_backward_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            direction: SearchDirection::Backward,
            ..SearchPattern::new("foo")
        });
        s.wrapscan = true;
        let m = s.next("foo bar", 0).unwrap();
        assert_eq!(m.start, 0); // wraps to end and finds the only match.
    }

    #[test]
    fn test_search_backward_no_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            direction: SearchDirection::Backward,
            ..SearchPattern::new("foo")
        });
        s.wrapscan = false;
        let m = s.next("foo bar foo", 0);
        assert!(m.is_none());
    }

    #[test]
    fn test_prev_forward_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("foo"));
        s.wrapscan = true;
        // From before the first match, prev wraps to the last match.
        let m = s.prev("foo bar foo", 0).unwrap();
        assert_eq!(m.start, 8);
    }

    #[test]
    fn test_prev_forward_no_wrapscan() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("foo"));
        s.wrapscan = false;
        // From before the first match there is no previous match.
        let m = s.prev("foo bar foo", 0);
        assert!(m.is_none());
    }

    #[test]
    fn test_next_at_last_char_forward() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new("x"));
        assert!(s.next("ab", 1).is_none());
    }

    #[test]
    fn test_prev_at_first_char_backward() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            direction: SearchDirection::Backward,
            ..SearchPattern::new("x")
        });
        assert!(s.prev("ab", 0).is_none());
    }

    #[test]
    fn test_find_all_empty_pattern() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new(""));
        let matches = s.find_all("abc");
        // Empty regex matches at every position, including after the last char.
        assert_eq!(matches.len(), 4);
        for (i, m) in matches.iter().enumerate() {
            assert_eq!(m.start, i);
            assert_eq!(m.end, i);
        }
    }

    #[test]
    fn test_find_all_invalid_regex() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern {
            pattern: "[".into(),
            regex: true,
            ..Default::default()
        });
        assert!(s.find_all("abc").is_empty());
    }

    #[test]
    fn test_word_under_cursor_multibyte() {
        let s = SearchState::new();
        let matches = s.word_under_cursor("αβ γ αβ", "αβ");
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].start, 0);
        assert_eq!(matches[1].start, 5);
    }

    #[test]
    fn test_word_under_cursor_smartcase() {
        let mut s = SearchState::new();
        s.smartcase = true;
        s.ignorecase = true;
        let matches = s.word_under_cursor("Foo foo Foo", "Foo");
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_set_word_search_escapes_regex() {
        let mut s = SearchState::new();
        s.set_word_search("a.b", false);
        assert!(!s.pattern.regex);
        let re = s.cached_regex.as_ref().unwrap();
        assert!(re.is_match("a.b"));
        assert!(!re.is_match("aXb"));
    }

    #[test]
    fn test_set_word_search_whole_word_regex_special() {
        let mut s = SearchState::new();
        s.set_word_search("a.b", true);
        let re = s.cached_regex.as_ref().unwrap();
        assert!(re.is_match("a.b x"));
        assert!(!re.is_match("a.bc"));
    }

    #[test]
    fn test_set_word_search_no_boundary_smartcase() {
        let mut s = SearchState::new();
        s.smartcase = true;
        s.set_word_search_no_boundary("World");
        assert!(s.pattern.case_sensitive);
    }

    #[test]
    fn test_set_pattern_empty_not_in_history() {
        let mut s = SearchState::new();
        s.set_pattern(SearchPattern::new(""));
        assert!(s.history.is_empty());
    }

    // --- Substitution edge tests ---

    #[test]
    fn test_substitute_state_new() {
        let sub = SubstituteState::new("a".into(), "b".into());
        assert_eq!(sub.pattern, "a");
        assert_eq!(sub.replacement, "b");
        assert!(sub.flags.is_empty());
        assert!(sub.count.is_none());
    }

    #[test]
    fn test_substitute_parse_full_word() {
        let sub = SubstituteState::parse("substitute/foo/bar/g").unwrap();
        assert_eq!(sub.pattern, "foo");
        assert_eq!(sub.replacement, "bar");
        assert!(sub.flags.contains(SubstituteFlags::GLOBAL));
    }

    #[test]
    fn test_substitute_parse_empty_replacement() {
        let sub = SubstituteState::parse("s/foo//g").unwrap();
        assert_eq!(sub.replacement, "");
    }

    #[test]
    fn test_substitute_parse_unknown_flags_ignored() {
        let sub = SubstituteState::parse("s/a/b/xyz").unwrap();
        assert!(sub.flags.is_empty());
    }

    #[test]
    fn test_substitute_with_capture_groups() {
        let sub = SubstituteState {
            pattern: r"(\w+) (\w+)".into(),
            replacement: "$2 $1".into(),
            flags: SubstituteFlags::empty(),
            count: None,
        };
        let (r, c) = sub.substitute("hello world");
        assert_eq!(r, "world hello");
        assert_eq!(c, 1);
    }

    #[test]
    fn test_substitute_global_empty_pattern() {
        let sub = SubstituteState {
            pattern: "".into(),
            replacement: "X".into(),
            flags: SubstituteFlags::GLOBAL,
            count: None,
        };
        let (r, c) = sub.substitute("ab");
        assert_eq!(r, "XaXbX");
        assert_eq!(c, 3);
    }

    #[test]
    fn test_substitute_invalid_regex_returns_original() {
        let sub = SubstituteState {
            pattern: "[bad".into(),
            replacement: "x".into(),
            flags: SubstituteFlags::empty(),
            count: None,
        };
        let (r, c) = sub.substitute("abc");
        assert_eq!(r, "abc");
        assert_eq!(c, 0);
    }

    #[test]
    fn test_substitute_empty_replacement() {
        let sub = SubstituteState {
            pattern: "foo".into(),
            replacement: "".into(),
            flags: SubstituteFlags::GLOBAL,
            count: None,
        };
        let (r, c) = sub.substitute("foo bar foo");
        assert_eq!(r, " bar ");
        assert_eq!(c, 2);
    }

    #[test]
    fn test_substitute_flags_operations() {
        let mut flags = SubstituteFlags::empty();
        flags |= SubstituteFlags::GLOBAL;
        flags |= SubstituteFlags::CONFIRM;
        assert!(flags.contains(SubstituteFlags::GLOBAL));
        assert!(flags.contains(SubstituteFlags::CONFIRM));
        flags.remove(SubstituteFlags::CONFIRM);
        assert!(!flags.contains(SubstituteFlags::CONFIRM));
        let toggled = flags ^ SubstituteFlags::GLOBAL;
        assert!(toggled.is_empty());
    }

    // --- Property-based tests ---

    impl quickcheck::Arbitrary for SearchDirection {
        fn arbitrary(g: &mut quickcheck::Gen) -> Self {
            if bool::arbitrary(g) {
                SearchDirection::Forward
            } else {
                SearchDirection::Backward
            }
        }
    }

    #[test]
    fn prop_direction_reverse_involution() {
        fn prop(d: SearchDirection) -> bool {
            d.reverse().reverse() == d
        }
        quickcheck(prop as fn(SearchDirection) -> bool);
    }

    #[test]
    fn prop_find_all_non_overlapping() {
        fn prop(text: String, pat: String) -> bool {
            let mut s = SearchState::new();
            s.set_pattern(SearchPattern {
                regex: false,
                ..SearchPattern::new(&pat)
            });
            let matches = s.find_all(&text);
            matches.iter().all(|m| m.start <= m.end)
                && matches.windows(2).all(|w| w[0].end <= w[1].start)
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_literal_pattern_matches_itself() {
        fn prop(pat: String) -> bool {
            let p = SearchPattern {
                regex: false,
                ..SearchPattern::new(&pat)
            };
            let re = p.to_regex().unwrap();
            pat.is_empty() || re.is_match(&pat)
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_forward_first_precedes_backward_last() {
        fn prop(text: String, pat: String) -> bool {
            if text.is_empty() || pat.is_empty() {
                return true;
            }
            let mut s = SearchState::new();
            s.set_pattern(SearchPattern {
                regex: false,
                ..SearchPattern::new(&pat)
            });
            let fwd = s.search_forward(&text, 0);
            let bwd = s.search_backward(&text, text.chars().count());
            match (fwd, bwd) {
                (Some(f), Some(b)) => f.start <= b.start && f.end <= b.end,
                (None, None) => true,
                _ => false,
            }
        }
        quickcheck(prop as fn(String, String) -> bool);
    }

    #[test]
    fn prop_byte_to_char_monotonic() {
        fn prop(text: String) -> bool {
            let mut positions: Vec<usize> =
                text.char_indices().map(|(i, c)| i + c.len_utf8()).collect();
            positions.insert(0, 0);
            positions.push(text.len());
            let chars: Vec<usize> = positions.iter().map(|&p| byte_to_char(&text, p)).collect();
            chars.windows(2).all(|w| w[0] <= w[1])
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_substitute_single_match_identity() {
        fn prop(text: String, replacement: String) -> bool {
            if text.is_empty() || replacement.contains('$') || replacement.contains('\\') {
                return true;
            }
            let escaped = regex::escape(&text);
            let sub = SubstituteState {
                pattern: escaped,
                replacement: replacement.clone(),
                flags: SubstituteFlags::empty(),
                count: None,
            };
            let (result, count) = sub.substitute(&(text.clone() + "X"));
            count == 1 && result == replacement + "X"
        }
        quickcheck(prop as fn(String, String) -> bool);
    }
}
