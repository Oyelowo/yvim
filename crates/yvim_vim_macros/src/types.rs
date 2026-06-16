//! Macro types and errors.

/// A recorded macro: sequence of key events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    pub name: char,
    pub keys: Vec<String>,
}

/// Errors that can occur during macro operations.
#[derive(thiserror::Error, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroError {
    #[error("Already recording a macro")]
    AlreadyRecording,
    #[error("Invalid macro register: {0}")]
    InvalidRegister(char),
    #[error("Not currently recording a macro")]
    NotRecording,
    #[error("Macro playback in progress")]
    PlaybackInProgress,
    #[error("Recursive macro playback detected: @{0}")]
    RecursiveMacro(char),
    #[error("Macro recursion limit reached: {0}")]
    RecursionLimit(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_clone_preserves_equality() {
        let original = Macro {
            name: 'a',
            keys: vec!["i".into(), "hello".into(), "<Esc>".into()],
        };
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn macro_equality_ignores_order() {
        let a = Macro {
            name: 'a',
            keys: vec!["x".into(), "y".into()],
        };
        let b = Macro {
            name: 'a',
            keys: vec!["y".into(), "x".into()],
        };
        assert_ne!(a, b);
    }

    #[test]
    fn macro_debug_includes_name_and_keys() {
        let mac = Macro {
            name: 'q',
            keys: vec!["j".into()],
        };
        let s = format!("{:?}", mac);
        assert!(s.contains("q"));
        assert!(s.contains("j"));
    }

    #[test]
    fn macro_error_display_messages() {
        assert_eq!(
            format!("{}", MacroError::AlreadyRecording),
            "Already recording a macro"
        );
        assert_eq!(
            format!("{}", MacroError::InvalidRegister('@')),
            "Invalid macro register: @"
        );
        assert_eq!(
            format!("{}", MacroError::NotRecording),
            "Not currently recording a macro"
        );
        assert_eq!(
            format!("{}", MacroError::PlaybackInProgress),
            "Macro playback in progress"
        );
        assert_eq!(
            format!("{}", MacroError::RecursiveMacro('a')),
            "Recursive macro playback detected: @a"
        );
        assert_eq!(
            format!("{}", MacroError::RecursionLimit(7)),
            "Macro recursion limit reached: 7"
        );
    }

    #[test]
    fn macro_error_traits_round_trip() {
        let err = MacroError::InvalidRegister('z');
        let copied = err;
        assert_eq!(err, copied);
        assert_eq!(format!("{}", err), format!("{}", copied));
    }
}
