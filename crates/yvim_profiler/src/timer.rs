//! Named timer tracking with aggregated statistics and flame-graph output.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FoldedStats {
    total: Duration,
    count: u64,
}

impl Default for FoldedStats {
    fn default() -> Self {
        Self {
            total: Duration::ZERO,
            count: 0,
        }
    }
}

/// Aggregated statistics for a single named timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerStats {
    /// Total elapsed time across all runs.
    pub total: Duration,
    /// Shortest single run.
    pub min: Duration,
    /// Longest single run.
    pub max: Duration,
    /// Number of times the timer was started and ended.
    pub count: u64,
}

impl TimerStats {
    /// Average duration per run.
    #[must_use]
    pub fn avg(&self) -> Duration {
        if self.count == 0 {
            Duration::ZERO
        } else {
            // Use nanosecond-level integer division so the full `u64` count is
            // handled correctly (`Duration / u32` would silently truncate).
            Duration::from_nanos((self.total.as_nanos() / u128::from(self.count)) as u64)
        }
    }
}

impl Default for TimerStats {
    fn default() -> Self {
        Self {
            total: Duration::ZERO,
            min: Duration::MAX,
            max: Duration::ZERO,
            count: 0,
        }
    }
}

/// A simple hierarchical profiler that tracks named sections.
///
/// # Example
///
/// ```
/// use yvim_profiler::Profiler;
/// use std::thread;
/// use std::time::Duration;
///
/// let mut profiler = Profiler::new();
/// profiler.start("sleep").unwrap();
/// thread::sleep(Duration::from_millis(1));
/// profiler.end("sleep").unwrap();
///
/// let stats = profiler.get_stats("sleep").unwrap();
/// assert_eq!(stats.count, 1);
/// assert!(stats.total >= Duration::from_millis(1));
/// ```
#[derive(Debug, Default)]
pub struct Profiler {
    active: HashMap<String, Instant>,
    stats: HashMap<String, TimerStats>,
    span_stack: Vec<String>,
    folded: HashMap<String, FoldedStats>,
}

impl Profiler {
    /// Create a new, empty profiler.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a named timer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TimerAlreadyActive`] if a timer with this name is already running.
    pub fn start(&mut self, name: impl Into<String>) -> Result<()> {
        let name = name.into();
        if self.active.contains_key(&name) {
            return Err(Error::TimerAlreadyActive(name));
        }
        self.active.insert(name, Instant::now());
        Ok(())
    }

    /// End a named timer and record its elapsed time.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TimerNotStarted`] if the timer was not started.
    pub fn end(&mut self, name: impl Into<String>) -> Result<Duration> {
        let name = name.into();
        let start = self
            .active
            .remove(&name)
            .ok_or_else(|| Error::TimerNotStarted(name.clone()))?;
        let elapsed = start.elapsed();

        let stats = self.stats.entry(name).or_default();
        stats.total += elapsed;
        stats.min = stats.min.min(elapsed);
        stats.max = stats.max.max(elapsed);
        stats.count += 1;

        Ok(elapsed)
    }

    /// Run a closure and time it under the given name.
    pub fn time<T>(&mut self, name: impl Into<String>, f: impl FnOnce() -> T) -> T {
        let name = name.into();
        // We intentionally ignore start errors here so that nested calls to the
        // same name don't panic — the outer timer wins.
        let _ = self.start(name.clone());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        let _ = self.end(name);
        match result {
            Ok(r) => r,
            Err(e) => std::panic::resume_unwind(e),
        }
    }

    /// Run a closure as a call-stack span and record it under a folded stack path.
    ///
    /// The closure receives `&mut Profiler` so that spans can be nested. Each
    /// completed span contributes one sample to the flame-graph data for its
    /// full stack path.
    ///
    /// # Example
    ///
    /// ```
    /// use yvim_profiler::Profiler;
    ///
    /// let mut profiler = Profiler::new();
    /// profiler.span("outer", |p| {
    ///     p.span("inner", |_p| {});
    /// });
    ///
    /// let fg = profiler.flamegraph();
    /// assert!(fg.contains("outer 1"));
    /// assert!(fg.contains("outer;inner 1"));
    /// ```
    pub fn span<T>(&mut self, name: impl Into<String>, f: impl FnOnce(&mut Profiler) -> T) -> T {
        let name = name.into();
        self.span_stack.push(name.clone());
        let start = Instant::now();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self)));

        let elapsed = start.elapsed();
        self.record_span(elapsed);

        // Pop this span (and any spans that were not properly closed before it).
        while let Some(top) = self.span_stack.last() {
            if top == &name {
                self.span_stack.pop();
                break;
            }
            self.span_stack.pop();
        }

        match result {
            Ok(r) => r,
            Err(e) => std::panic::resume_unwind(e),
        }
    }

    /// Record one sample for the span currently on top of the stack.
    fn record_span(&mut self, elapsed: Duration) {
        if self.span_stack.is_empty() {
            return;
        }
        let path = self.span_stack.join(";");
        let entry = self.folded.entry(path).or_default();
        entry.total += elapsed;
        entry.count += 1;
    }

    /// Get statistics for a named timer, if any recordings exist.
    #[must_use]
    pub fn get_stats(&self, name: &str) -> Option<TimerStats> {
        self.stats.get(name).copied()
    }

    /// Returns `true` if the named timer is currently active.
    #[must_use]
    pub fn is_active(&self, name: &str) -> bool {
        self.active.contains_key(name)
    }

    /// Return a reference to all accumulated statistics.
    #[must_use]
    pub fn all_stats(&self) -> &HashMap<String, TimerStats> {
        &self.stats
    }

    /// Clear all statistics, active timers, and flame-graph samples.
    pub fn clear(&mut self) {
        self.active.clear();
        self.stats.clear();
        self.span_stack.clear();
        self.folded.clear();
    }

    /// Generate a human-readable report sorted by total time (descending).
    #[must_use]
    pub fn report(&self) -> String {
        if self.stats.is_empty() {
            return "Profile Report: no data".to_string();
        }

        let mut entries: Vec<(&String, &TimerStats)> = self.stats.iter().collect();
        entries.sort_by_key(|a| std::cmp::Reverse(a.1.total));

        let mut lines = vec!["Profile Report:".to_string()];
        lines.push(format!(
            "  {:<24} {:>8} {:>12} {:>12} {:>12} {:>12}",
            "Name", "Count", "Total", "Avg", "Min", "Max"
        ));

        for (name, s) in entries {
            lines.push(format!(
                "  {:<24} {:>8} {:>12?} {:>12?} {:>12?} {:>12?}",
                name,
                s.count,
                s.total,
                s.avg(),
                s.min,
                s.max
            ));
        }

        lines.join("\n")
    }

    /// Emit the collected spans as a folded-stack flame graph.
    ///
    /// The returned format is one line per unique stack path, where frames are
    /// separated by `;` and the last field is the sample count. This is the
    /// format consumed by `flamegraph.pl` and `inferno-flamegraph`.
    ///
    /// Returns an empty string when no spans have been recorded.
    #[must_use]
    pub fn flamegraph(&self) -> String {
        if self.folded.is_empty() {
            return String::new();
        }

        let mut lines: Vec<String> = self
            .folded
            .iter()
            .map(|(path, stats)| format!("{} {}", path, stats.count))
            .collect();
        lines.sort();
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_basic_timing() {
        let mut p = Profiler::new();
        p.start("a").unwrap();
        thread::sleep(Duration::from_millis(5));
        let elapsed = p.end("a").unwrap();
        assert!(elapsed >= Duration::from_millis(5));

        let stats = p.get_stats("a").unwrap();
        assert_eq!(stats.count, 1);
        assert_eq!(stats.min, stats.max);
        assert_eq!(stats.min, stats.total);
    }

    #[test]
    fn test_multiple_runs() {
        let mut p = Profiler::new();
        for _ in 0..3 {
            p.start("loop").unwrap();
            thread::sleep(Duration::from_millis(1));
            p.end("loop").unwrap();
        }
        let stats = p.get_stats("loop").unwrap();
        assert_eq!(stats.count, 3);
        assert!(stats.total >= Duration::from_millis(3));
        assert!(stats.min <= stats.max);
    }

    #[test]
    fn test_time_helper() {
        let mut p = Profiler::new();
        let result = p.time("work", || {
            thread::sleep(Duration::from_millis(2));
            42
        });
        assert_eq!(result, 42);
        assert_eq!(p.get_stats("work").unwrap().count, 1);
    }

    #[test]
    fn test_report_sorted() {
        let mut p = Profiler::new();
        p.start("fast").unwrap();
        p.end("fast").unwrap();

        p.start("slow").unwrap();
        thread::sleep(Duration::from_millis(10));
        p.end("slow").unwrap();

        let report = p.report();
        let slow_pos = report.find("slow").unwrap();
        let fast_pos = report.find("fast").unwrap();
        assert!(slow_pos < fast_pos);
    }

    #[test]
    fn test_double_start_errors() {
        let mut p = Profiler::new();
        p.start("x").unwrap();
        assert_eq!(p.start("x"), Err(Error::TimerAlreadyActive("x".into())));
    }

    #[test]
    fn test_end_without_start_errors() {
        let mut p = Profiler::new();
        assert_eq!(p.end("x"), Err(Error::TimerNotStarted("x".into())));
    }

    #[test]
    fn test_clear() {
        let mut p = Profiler::new();
        p.start("x").unwrap();
        p.end("x").unwrap();
        p.clear();
        assert!(p.get_stats("x").is_none());
    }

    #[test]
    fn test_is_active() {
        let mut p = Profiler::new();
        assert!(!p.is_active("x"));
        p.start("x").unwrap();
        assert!(p.is_active("x"));
        p.end("x").unwrap();
        assert!(!p.is_active("x"));
    }

    #[test]
    fn test_avg_with_zero_count() {
        let stats = TimerStats::default();
        assert_eq!(stats.avg(), Duration::ZERO);
    }

    #[test]
    fn test_empty_report() {
        let p = Profiler::new();
        assert_eq!(p.report(), "Profile Report: no data");
    }

    #[test]
    fn test_span_records_samples() {
        let mut p = Profiler::new();
        let result = p.span("work", |_p| {
            thread::sleep(Duration::from_millis(1));
            42
        });
        assert_eq!(result, 42);
        assert!(p.flamegraph().contains("work 1"));
    }

    #[test]
    fn test_span_nesting() {
        let mut p = Profiler::new();
        p.span("outer", |p| {
            p.span("inner", |_p| {
                thread::sleep(Duration::from_millis(1));
            });
        });

        let fg = p.flamegraph();
        assert!(fg.contains("outer 1"));
        assert!(fg.contains("outer;inner 1"));
    }

    #[test]
    fn test_flamegraph_format() {
        let mut p = Profiler::new();
        p.span("a", |p| {
            p.span("b", |_p| {});
        });
        p.span("a", |p| {
            p.span("c", |_p| {});
        });

        let fg = p.flamegraph();
        let lines: Vec<&str> = fg.lines().collect();
        assert_eq!(lines, vec!["a 2", "a;b 1", "a;c 1"]);
    }

    #[test]
    fn test_flamegraph_empty() {
        let p = Profiler::new();
        assert!(p.flamegraph().is_empty());
    }

    #[test]
    fn test_clear_clears_spans() {
        let mut p = Profiler::new();
        p.span("x", |_p| {});
        p.clear();
        assert!(p.flamegraph().is_empty());
    }

    #[test]
    fn test_default_same_as_new() {
        let mut new_p = Profiler::new();
        let mut def_p = Profiler::default();
        new_p.start("x").unwrap();
        def_p.start("x").unwrap();
        assert!(new_p.is_active("x"));
        assert!(def_p.is_active("x"));
    }

    #[test]
    fn test_multiple_named_timers_independent() {
        let mut p = Profiler::new();
        p.start("a").unwrap();
        p.start("b").unwrap();
        p.end("a").unwrap();
        p.end("b").unwrap();
        assert_eq!(p.get_stats("a").unwrap().count, 1);
        assert_eq!(p.get_stats("b").unwrap().count, 1);
        assert!(!p.is_active("a"));
        assert!(!p.is_active("b"));
    }

    #[test]
    fn test_time_runs_once() {
        let mut p = Profiler::new();
        let mut calls = 0;
        p.time("work", || {
            calls += 1;
            calls
        });
        assert_eq!(calls, 1);
        assert_eq!(p.get_stats("work").unwrap().count, 1);
    }

    #[test]
    fn test_time_panic_ends_timer() {
        let mut p = Profiler::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            p.time("work", || panic!("boom"));
        }));
        assert!(result.is_err());
        assert!(!p.is_active("work"));
        assert_eq!(p.get_stats("work").unwrap().count, 1);
    }

    #[test]
    fn test_span_same_name_sequential_accumulates() {
        let mut p = Profiler::new();
        p.span("work", |_p| {});
        p.span("work", |_p| {});
        assert!(p.flamegraph().contains("work 2"));
    }

    #[test]
    fn test_span_deep_nesting() {
        let mut p = Profiler::new();
        p.span("a", |p| {
            p.span("b", |p| {
                p.span("c", |_p| {});
            });
        });
        assert!(p.span_stack.is_empty());
        let fg = p.flamegraph();
        assert!(fg.contains("a 1"));
        assert!(fg.contains("a;b 1"));
        assert!(fg.contains("a;b;c 1"));
    }

    #[test]
    fn test_span_panic_restores_stack() {
        let mut p = Profiler::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            p.span("outer", |p| {
                p.span("inner", |_p| panic!("boom"));
            });
        }));
        assert!(result.is_err());
        assert!(p.span_stack.is_empty());
        assert!(p.flamegraph().contains("outer 1"));
        assert!(p.flamegraph().contains("outer;inner 1"));
    }

    #[test]
    fn test_all_stats_returns_data() {
        let mut p = Profiler::new();
        p.start("a").unwrap();
        p.end("a").unwrap();
        p.start("b").unwrap();
        p.end("b").unwrap();
        let all = p.all_stats();
        assert_eq!(all.len(), 2);
        assert!(all.contains_key("a"));
        assert!(all.contains_key("b"));
    }

    #[test]
    fn test_report_headers() {
        let mut p = Profiler::new();
        p.start("zzz").unwrap();
        p.end("zzz").unwrap();
        let report = p.report();
        assert!(report.starts_with("Profile Report:\n"));
        assert!(report.contains("Name"));
        assert!(report.contains("Count"));
        assert!(report.contains("Total"));
        assert!(report.contains("Avg"));
        assert!(report.contains("Min"));
        assert!(report.contains("Max"));
        assert!(report.contains("zzz"));
    }

    #[test]
    fn test_clear_clears_active() {
        let mut p = Profiler::new();
        p.start("x").unwrap();
        p.clear();
        assert!(!p.is_active("x"));
        assert!(p.get_stats("x").is_none());
        assert!(p.flamegraph().is_empty());
    }

    #[test]
    fn test_start_accepts_string() {
        let mut p = Profiler::new();
        p.start(String::from("owned")).unwrap();
        assert!(p.is_active("owned"));
        p.end(String::from("owned")).unwrap();
    }

    #[test]
    fn test_timer_stats_default_invariants() {
        let stats = TimerStats::default();
        assert_eq!(stats.total, Duration::ZERO);
        assert_eq!(stats.min, Duration::MAX);
        assert_eq!(stats.max, Duration::ZERO);
        assert_eq!(stats.count, 0);
    }

    #[test]
    fn test_timer_stats_avg_large_count() {
        let count = u64::from(u32::MAX) + 1;
        let stats = TimerStats {
            total: Duration::from_secs(10),
            min: Duration::from_nanos(1),
            max: Duration::from_secs(10),
            count,
        };
        let expected = Duration::from_nanos(10_000_000_000 / count);
        assert_eq!(stats.avg(), expected);
    }

    #[test]
    fn test_timer_stats_avg_exact_division() {
        let stats = TimerStats {
            total: Duration::from_millis(100),
            min: Duration::from_millis(100),
            max: Duration::from_millis(100),
            count: 4,
        };
        assert_eq!(stats.avg(), Duration::from_millis(25));
    }

    #[test]
    fn test_timer_stats_copy_and_eq() {
        let a = TimerStats {
            total: Duration::from_secs(1),
            min: Duration::from_secs(1),
            max: Duration::from_secs(1),
            count: 1,
        };
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn test_flamegraph_multiple_samples_sorted() {
        let mut p = Profiler::new();
        p.span("z", |_p| {});
        p.span("a", |_p| {});
        p.span("a", |_p| {});
        let fg = p.flamegraph();
        let lines: Vec<&str> = fg.lines().collect();
        assert_eq!(lines, vec!["a 2", "z 1"]);
    }

    #[test]
    fn qc_avg_zero_when_count_zero() {
        fn prop(total_nanos: u64) -> bool {
            let stats = TimerStats {
                total: Duration::from_nanos(total_nanos),
                min: Duration::ZERO,
                max: Duration::ZERO,
                count: 0,
            };
            stats.avg() == Duration::ZERO
        }
        quickcheck::quickcheck(prop as fn(u64) -> bool);
    }

    #[test]
    fn qc_avg_times_count_le_total() {
        fn prop(total_nanos: u64, count: u64) -> bool {
            let stats = TimerStats {
                total: Duration::from_nanos(total_nanos),
                min: Duration::ZERO,
                max: Duration::from_nanos(total_nanos),
                count,
            };
            let avg = stats.avg();
            avg.as_nanos() * u128::from(count) <= stats.total.as_nanos()
        }
        quickcheck::quickcheck(prop as fn(u64, u64) -> bool);
    }

    #[test]
    fn qc_avg_exact_when_divisible() {
        fn prop(count: u64) -> bool {
            if count == 0 {
                return true;
            }
            let factor = 100u64;
            let Some(total_nanos) = count.checked_mul(factor) else {
                return true;
            };
            let total = Duration::from_nanos(total_nanos);
            let stats = TimerStats {
                total,
                min: total,
                max: total,
                count,
            };
            stats.avg() == Duration::from_nanos(factor)
        }
        quickcheck::quickcheck(prop as fn(u64) -> bool);
    }

    #[test]
    fn qc_flamegraph_lines_sorted() {
        fn prop(names: Vec<String>) -> bool {
            let mut p = Profiler::new();
            for name in &names {
                let sanitized: String =
                    name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                let name = if sanitized.is_empty() {
                    "x"
                } else {
                    &sanitized
                };
                p.span(name, |_p| {});
            }
            let fg = p.flamegraph();
            let lines: Vec<&str> = fg.lines().collect();
            let sorted = {
                let mut s = lines.clone();
                s.sort();
                s
            };
            lines == sorted
                && lines.iter().all(|l| {
                    l.rsplit(' ')
                        .next()
                        .and_then(|n| n.parse::<u64>().ok())
                        .is_some()
                })
        }
        quickcheck::quickcheck(prop as fn(Vec<String>) -> bool);
    }
}
