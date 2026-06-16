//! Parsing and tracking of LSP `$/progress` notifications.

use std::collections::HashMap;
use std::fmt;

use crate::ProgressValue;

/// Token used to identify a progress report.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProgressToken {
    Number(i64),
    String(String),
}

impl ProgressToken {
    /// Returns a display string for the token. Numeric tokens are rendered as
    /// numbers so they round-trip through string-based APIs when possible.
    pub fn as_str(&self) -> String {
        match self {
            ProgressToken::Number(n) => n.to_string(),
            ProgressToken::String(s) => s.clone(),
        }
    }
}

impl fmt::Display for ProgressToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProgressToken::Number(n) => write!(f, "{n}"),
            ProgressToken::String(s) => write!(f, "{s}"),
        }
    }
}

impl From<i64> for ProgressToken {
    fn from(value: i64) -> Self {
        ProgressToken::Number(value)
    }
}

impl From<String> for ProgressToken {
    fn from(value: String) -> Self {
        ProgressToken::String(value)
    }
}

impl From<&str> for ProgressToken {
    fn from(value: &str) -> Self {
        value
            .parse::<i64>()
            .map(ProgressToken::Number)
            .unwrap_or_else(|_| ProgressToken::String(value.to_string()))
    }
}

/// Current state of a single progress report.
#[derive(Debug, Clone, Default)]
pub struct ProgressState {
    pub title: Option<String>,
    pub message: Option<String>,
    pub percentage: Option<u32>,
    pub cancellable: bool,
}

/// Tracks active `$/progress` reports by token.
#[derive(Debug, Default)]
pub struct ProgressTracker {
    items: HashMap<ProgressToken, ProgressState>,
}

impl ProgressTracker {
    /// Create a new, empty progress tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a progress value for `token`. Returns `true` when the token was
    /// already known (i.e. the report is an update), `false` for new reports or
    /// after an `End` value removes the token.
    pub fn update(&mut self, token: ProgressToken, value: ProgressValue) -> bool {
        match value {
            ProgressValue::Begin {
                title,
                message,
                cancellable,
            } => {
                let had = self.items.contains_key(&token);
                let state = ProgressState {
                    title: Some(title),
                    message,
                    percentage: None,
                    cancellable: cancellable.unwrap_or(false),
                };
                self.items.insert(token, state);
                had
            }
            ProgressValue::Report {
                message,
                percentage,
                cancellable,
            } => {
                let state = self.items.entry(token).or_default();
                if let Some(message) = message {
                    state.message = Some(message);
                }
                if let Some(percentage) = percentage {
                    state.percentage = Some(percentage);
                }
                if let Some(cancellable) = cancellable {
                    state.cancellable = cancellable;
                }
                true
            }
            ProgressValue::End { message } => {
                if let Some(state) = self.items.get_mut(&token)
                    && let Some(message) = message
                {
                    state.message = Some(message);
                }
                self.items.remove(&token).is_some()
            }
        }
    }

    /// Get the current state for a token, if any.
    pub fn get(&self, token: &ProgressToken) -> Option<&ProgressState> {
        self.items.get(token)
    }

    /// Remove a token and return its final state.
    pub fn remove(&mut self, token: &ProgressToken) -> Option<ProgressState> {
        self.items.remove(token)
    }

    /// Returns `true` if a progress report is currently active for `token`.
    pub fn is_active(&self, token: &ProgressToken) -> bool {
        self.items.contains_key(token)
    }

    /// Iterate over all active progress states.
    pub fn iter(&self) -> impl Iterator<Item = (&ProgressToken, &ProgressState)> {
        self.items.iter()
    }
}

/// Parse the params of a `$/progress` notification.
///
/// Returns `Some((token, value))` when the notification follows the expected
/// `WorkDoneProgress` shape.
pub fn parse_progress_notification(
    params: &serde_json::Value,
) -> Option<(ProgressToken, ProgressValue)> {
    let token = match params.get("token")? {
        serde_json::Value::Number(n) => ProgressToken::Number(n.as_i64()?),
        serde_json::Value::String(s) => ProgressToken::String(s.clone()),
        _ => return None,
    };

    let value_obj = params.get("value")?;
    let kind = value_obj.get("kind")?.as_str()?;

    let value = match kind {
        "begin" => ProgressValue::Begin {
            title: value_obj.get("title")?.as_str()?.to_string(),
            message: value_obj
                .get("message")
                .and_then(|m| m.as_str())
                .map(|s| s.to_string()),
            cancellable: value_obj.get("cancellable").and_then(|v| v.as_bool()),
        },
        "report" => ProgressValue::Report {
            message: value_obj
                .get("message")
                .and_then(|m| m.as_str())
                .map(|s| s.to_string()),
            percentage: value_obj
                .get("percentage")
                .and_then(|v| v.as_u64())
                .map(|u| u as u32),
            cancellable: value_obj.get("cancellable").and_then(|v| v.as_bool()),
        },
        "end" => ProgressValue::End {
            message: value_obj
                .get("message")
                .and_then(|m| m.as_str())
                .map(|s| s.to_string()),
        },
        _ => return None,
    };

    Some((token, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_progress_begin() {
        let params = serde_json::json!({
            "token": "indexer",
            "value": {
                "kind": "begin",
                "title": "Indexing",
                "message": "Starting",
                "cancellable": true,
                "percentage": 0
            }
        });
        let (token, value) = parse_progress_notification(&params).unwrap();
        assert_eq!(token, ProgressToken::String("indexer".to_string()));
        assert!(
            matches!(value, ProgressValue::Begin { title, cancellable: Some(true), .. } if title == "Indexing")
        );
    }

    #[test]
    fn test_parse_progress_report_numeric_token() {
        let params = serde_json::json!({
            "token": 42,
            "value": {
                "kind": "report",
                "message": "halfway",
                "percentage": 50
            }
        });
        let (token, value) = parse_progress_notification(&params).unwrap();
        assert_eq!(token, ProgressToken::Number(42));
        assert!(
            matches!(value, ProgressValue::Report { message: Some(ref m), percentage: Some(50), .. } if m == "halfway")
        );
    }

    #[test]
    fn test_parse_progress_end() {
        let params = serde_json::json!({
            "token": "indexer",
            "value": { "kind": "end", "message": "Done" }
        });
        let (token, value) = parse_progress_notification(&params).unwrap();
        assert_eq!(token, ProgressToken::String("indexer".to_string()));
        assert!(matches!(value, ProgressValue::End { message: Some(ref m) } if m == "Done"));
    }

    #[test]
    fn test_parse_progress_unknown_kind_ignored() {
        let params = serde_json::json!({
            "token": "x",
            "value": { "kind": "middle" }
        });
        assert!(parse_progress_notification(&params).is_none());
    }

    #[test]
    fn test_progress_tracker_lifecycle() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::String("t".to_string());

        assert!(!tracker.update(
            token.clone(),
            ProgressValue::Begin {
                title: "Build".into(),
                message: None,
                cancellable: Some(false),
            }
        ));
        let state = tracker.get(&token).unwrap();
        assert_eq!(state.title.as_deref(), Some("Build"));
        assert!(!state.cancellable);

        tracker.update(
            token.clone(),
            ProgressValue::Report {
                message: Some("50%".into()),
                percentage: Some(50),
                cancellable: Some(true),
            },
        );
        let state = tracker.get(&token).unwrap();
        assert_eq!(state.message.as_deref(), Some("50%"));
        assert_eq!(state.percentage, Some(50));
        assert!(state.cancellable);

        assert!(tracker.update(token.clone(), ProgressValue::End { message: None }));
        assert!(tracker.get(&token).is_none());
    }

    #[test]
    fn test_progress_tracker_string_token_from_str() {
        let token: ProgressToken = "123".into();
        assert_eq!(token, ProgressToken::Number(123));
    }

    #[test]
    fn test_progress_token_from_str_non_numeric() {
        let token: ProgressToken = "abc".into();
        assert_eq!(token, ProgressToken::String("abc".into()));
    }

    #[test]
    fn test_progress_token_from_str_negative_number() {
        let token: ProgressToken = "-5".into();
        assert_eq!(token, ProgressToken::Number(-5));
    }

    #[test]
    fn test_progress_token_display() {
        assert_eq!(ProgressToken::Number(42).to_string(), "42");
        assert_eq!(ProgressToken::String("x".into()).to_string(), "x");
    }

    #[test]
    fn test_progress_token_as_str_round_trip() {
        let n = ProgressToken::Number(99);
        assert_eq!(n.as_str(), "99");
        let s = ProgressToken::String("hello".into());
        assert_eq!(s.as_str(), "hello");
    }

    #[test]
    fn test_progress_tracker_begin_existing_returns_true() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::String("t".into());
        tracker.update(
            token.clone(),
            ProgressValue::Begin {
                title: "A".into(),
                message: None,
                cancellable: None,
            },
        );
        assert!(tracker.update(
            token.clone(),
            ProgressValue::Begin {
                title: "B".into(),
                message: None,
                cancellable: None,
            },
        ));
        assert_eq!(tracker.get(&token).unwrap().title.as_deref(), Some("B"));
    }

    #[test]
    fn test_progress_tracker_end_unknown_returns_false() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::String("t".into());
        assert!(!tracker.update(token, ProgressValue::End { message: None }));
    }

    #[test]
    fn test_progress_tracker_report_unknown_creates_default() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::String("t".into());
        tracker.update(
            token.clone(),
            ProgressValue::Report {
                message: Some("m".into()),
                percentage: Some(10),
                cancellable: Some(true),
            },
        );
        let state = tracker.get(&token).unwrap();
        assert_eq!(state.message.as_deref(), Some("m"));
        assert_eq!(state.percentage, Some(10));
        assert!(state.cancellable);
        assert!(state.title.is_none());
    }

    #[test]
    fn test_progress_tracker_is_active_remove_iter() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::Number(1);
        assert!(!tracker.is_active(&token));
        tracker.update(
            token.clone(),
            ProgressValue::Begin {
                title: "T".into(),
                message: None,
                cancellable: None,
            },
        );
        assert!(tracker.is_active(&token));
        assert_eq!(tracker.iter().count(), 1);

        let removed = tracker.remove(&token).unwrap();
        assert_eq!(removed.title.as_deref(), Some("T"));
        assert!(!tracker.is_active(&token));
        assert!(tracker.remove(&token).is_none());
    }

    #[test]
    fn test_progress_tracker_end_sets_message_before_removal() {
        let mut tracker = ProgressTracker::new();
        let token = ProgressToken::String("t".into());
        tracker.update(
            token.clone(),
            ProgressValue::Begin {
                title: "T".into(),
                message: Some("started".into()),
                cancellable: None,
            },
        );
        tracker.update(
            token.clone(),
            ProgressValue::End {
                message: Some("finished".into()),
            },
        );
        assert!(tracker.get(&token).is_none());
    }

    #[test]
    fn test_parse_progress_missing_fields_returns_none() {
        assert!(parse_progress_notification(&serde_json::json!({})).is_none());
        assert!(parse_progress_notification(&serde_json::json!({ "token": "x" })).is_none());
        assert!(
            parse_progress_notification(&serde_json::json!({ "token": "x", "value": {} }))
                .is_none()
        );
        assert!(
            parse_progress_notification(
                &serde_json::json!({ "token": true, "value": { "kind": "begin", "title": "x" } })
            )
            .is_none()
        );
    }

    #[test]
    fn test_parse_progress_begin_missing_title_returns_none() {
        let params = serde_json::json!({
            "token": "x",
            "value": { "kind": "begin" }
        });
        assert!(parse_progress_notification(&params).is_none());
    }

    #[test]
    fn test_parse_progress_report_omitted_fields() {
        let params = serde_json::json!({
            "token": "x",
            "value": { "kind": "report" }
        });
        let (_, value) = parse_progress_notification(&params).unwrap();
        assert!(matches!(
            value,
            ProgressValue::Report {
                message: None,
                percentage: None,
                cancellable: None
            }
        ));
    }

    #[test]
    fn test_parse_progress_end_no_message() {
        let params = serde_json::json!({
            "token": "x",
            "value": { "kind": "end" }
        });
        let (_, value) = parse_progress_notification(&params).unwrap();
        assert!(matches!(value, ProgressValue::End { message: None }));
    }

    quickcheck::quickcheck! {
        fn progress_token_as_str_round_trip_string(s: String) -> bool {
            let token = ProgressToken::String(s.clone());
            token.as_str() == s
        }

        fn progress_token_from_i64_round_trip(n: i64) -> bool {
            let token: ProgressToken = n.into();
            token.as_str() == n.to_string()
        }
    }
}
