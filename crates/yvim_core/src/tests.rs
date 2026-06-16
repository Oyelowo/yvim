//! Exhaustive serde round-trip tests for `yvim_core` public types.

use crate::{
    Anchor, BorderStyle, BufferId, BufferType, Cell, CellAttributes, CodeActionKind, Color,
    CompletionItemKind, ConcealCursorMode, DiagnosticSeverity, DocumentChange,
    DocumentHighlightKind, Encoding, FileFormat, FoldingRangeKind, HighlightGroup, InlayHintKind,
    InsertTextFormat, InsertTextMode, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, Location,
    MediaKeyCode, MessageType, Mode, ModifierKeyCode, MouseButton, MouseEvent, MouseEventKind,
    Position, ProcessId, Range, RequestId, ScrollDirection, SelectMode, SemanticTokenModifier,
    SemanticTokenType, ServerId, SignColumnMode, SplitDirection, SymbolKind, TabpageId,
    TextDocumentItem, TextEdit, TimerId, VisualMode, WindowId, WindowRelative, WorkspaceEdit,
};

macro_rules! roundtrip_unit_enum {
    ($ty:ty, [ $( $variant:ident ),* $(,)? ]) => {
        {
            $(
                let value = <$ty>::$variant;
                let json = serde_json::to_string(&value).expect(concat!("serialize ", stringify!($variant)));
                let decoded: $ty = serde_json::from_str(&json).expect(concat!("deserialize ", stringify!($variant)));
                assert_eq!(value, decoded, "round-trip failed for {}::{}", stringify!($ty), stringify!($variant));
            )*
        }
    };
}

#[test]
fn buffer_enums_roundtrip() {
    roundtrip_unit_enum!(FileFormat, [Unix, Dos, Mac]);
    roundtrip_unit_enum!(
        Encoding,
        [
            UTF8, UTF16BE, UTF16LE, UTF32BE, UTF32LE, Latin1, ShiftJIS, EUCJP, GB2312, GBK, Big5
        ]
    );
    roundtrip_unit_enum!(
        BufferType,
        [Normal, Terminal, Prompt, Nofile, Acwrite, Help, Quickfix]
    );
    roundtrip_unit_enum!(SignColumnMode, [Auto, Yes, No, Number]);
    roundtrip_unit_enum!(
        ConcealCursorMode,
        [None, Normal, Visual, Insert, Command, All]
    );
}

#[test]
fn diagnostic_enums_roundtrip() {
    roundtrip_unit_enum!(DiagnosticSeverity, [Error, Warning, Information, Hint]);
    roundtrip_unit_enum!(
        CompletionItemKind,
        [
            Text,
            Method,
            Function,
            Constructor,
            Field,
            Variable,
            Class,
            Interface,
            Module,
            Property,
            Unit,
            Value,
            Enum,
            Keyword,
            Snippet,
            Color,
            File,
            Reference,
            Folder,
            EnumMember,
            Constant,
            Struct,
            Event,
            Operator,
            TypeParameter
        ]
    );
    roundtrip_unit_enum!(
        SymbolKind,
        [
            File,
            Module,
            Namespace,
            Package,
            Class,
            Method,
            Property,
            Field,
            Constructor,
            Enum,
            Interface,
            Function,
            Variable,
            Constant,
            String,
            Number,
            Boolean,
            Array,
            Object,
            Key,
            Null,
            EnumMember,
            Struct,
            Event,
            Operator,
            TypeParameter
        ]
    );
    roundtrip_unit_enum!(MessageType, [Error, Warning, Info, Log]);
    roundtrip_unit_enum!(DocumentHighlightKind, [Text, Read, Write]);
    roundtrip_unit_enum!(InsertTextFormat, [PlainText, Snippet]);
    roundtrip_unit_enum!(InsertTextMode, [AsIs, AdjustIndentation]);
    roundtrip_unit_enum!(
        CodeActionKind,
        [
            Empty,
            QuickFix,
            Refactor,
            RefactorExtract,
            RefactorInline,
            RefactorRewrite,
            Source,
            SourceOrganizeImports,
            SourceFixAll
        ]
    );
    roundtrip_unit_enum!(FoldingRangeKind, [Comment, Imports, Region]);
    roundtrip_unit_enum!(InlayHintKind, [Type, Parameter]);
    roundtrip_unit_enum!(
        SemanticTokenType,
        [
            Namespace,
            Type,
            Class,
            Enum,
            Interface,
            Struct,
            TypeParameter,
            Parameter,
            Variable,
            Property,
            EnumMember,
            Event,
            Function,
            Method,
            Macro,
            Keyword,
            Modifier,
            Comment,
            String,
            Number,
            Regexp,
            Operator
        ]
    );
    roundtrip_unit_enum!(
        SemanticTokenModifier,
        [
            Declaration,
            Definition,
            Readonly,
            Static,
            Deprecated,
            Abstract,
            Async,
            Modification,
            Documentation,
            DefaultLibrary
        ]
    );
}

#[test]
fn event_enums_roundtrip() {
    roundtrip_unit_enum!(KeyEventKind, [Press, Release, Repeat]);
    roundtrip_unit_enum!(
        MouseButton,
        [
            Left,
            Right,
            Middle,
            ScrollUp,
            ScrollDown,
            ScrollLeft,
            ScrollRight,
            Back,
            Forward
        ]
    );
    roundtrip_unit_enum!(
        MouseEventKind,
        [Down, Up, Drag, ScrollUp, ScrollDown, Moved]
    );
    roundtrip_unit_enum!(
        MediaKeyCode,
        [
            Play,
            Pause,
            PlayPause,
            Reverse,
            Stop,
            FastForward,
            Rewind,
            NextTrack,
            PrevTrack,
            Record,
            LowerVolume,
            RaiseVolume,
            MuteVolume
        ]
    );
    roundtrip_unit_enum!(
        ModifierKeyCode,
        [
            LeftShift,
            LeftControl,
            LeftAlt,
            LeftSuper,
            LeftHyper,
            LeftMeta,
            RightShift,
            RightControl,
            RightAlt,
            RightSuper,
            RightHyper,
            RightMeta,
            IsoLevel3Shift,
            IsoLevel5Shift
        ]
    );

    let key_codes = vec![
        KeyCode::Char('a'),
        KeyCode::Char('🦀'),
        KeyCode::F(1),
        KeyCode::F(24),
        KeyCode::Backspace,
        KeyCode::Enter,
        KeyCode::Left,
        KeyCode::Up,
        KeyCode::Home,
        KeyCode::PageUp,
        KeyCode::Escape,
        KeyCode::Media(MediaKeyCode::Play),
        KeyCode::Modifier(ModifierKeyCode::LeftControl),
    ];
    for code in key_codes {
        let json = serde_json::to_string(&code).unwrap();
        let decoded: KeyCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, decoded);
    }

    let event = KeyEvent::new(
        KeyCode::Char('x'),
        KeyModifiers::CONTROL,
        KeyEventKind::Press,
    );
    let json = serde_json::to_string(&event).unwrap();
    let decoded: KeyEvent = serde_json::from_str(&json).unwrap();
    assert_eq!(event, decoded);

    let mods = vec![
        KeyModifiers::empty(),
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::SUPER,
        KeyModifiers::HYPER,
        KeyModifiers::META,
        KeyModifiers::SHIFT | KeyModifiers::CONTROL,
        KeyModifiers::all(),
    ];
    for modifiers in mods {
        let event = KeyEvent::new(KeyCode::Char('a'), modifiers, KeyEventKind::Press);
        let json = serde_json::to_string(&event).unwrap();
        let decoded: KeyEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(event, decoded);
    }

    let mouse = MouseEvent::new(
        MouseEventKind::Down,
        20,
        10,
        KeyModifiers::SHIFT,
        Some(MouseButton::Left),
    );
    let json = serde_json::to_string(&mouse).unwrap();
    let decoded: MouseEvent = serde_json::from_str(&json).unwrap();
    assert_eq!(mouse, decoded);
}

#[test]
fn layout_enums_roundtrip() {
    roundtrip_unit_enum!(Anchor, [NW, NE, SW, SE]);
    roundtrip_unit_enum!(BorderStyle, [None, Single, Double, Rounded, Solid, Shadow]);
    roundtrip_unit_enum!(ScrollDirection, [Up, Down]);
    roundtrip_unit_enum!(SplitDirection, [Horizontal, Vertical]);
    roundtrip_unit_enum!(WindowRelative, [Editor, Win, Cursor, Mouse]);
}

#[test]
fn mode_enums_roundtrip() {
    roundtrip_unit_enum!(
        Mode,
        [
            Normal,
            Insert,
            Replace,
            CommandLine,
            Ex,
            Terminal,
            OperatorPending,
            InsertNormal,
            InsertVisual
        ]
    );
    roundtrip_unit_enum!(VisualMode, [Char, Line, Block]);
    roundtrip_unit_enum!(SelectMode, [Char, Line, Block]);

    let modes = vec![
        Mode::Visual(VisualMode::Char),
        Mode::Visual(VisualMode::Line),
        Mode::Visual(VisualMode::Block),
        Mode::Select(SelectMode::Char),
        Mode::Select(SelectMode::Line),
        Mode::Select(SelectMode::Block),
    ];
    for mode in modes {
        let json = serde_json::to_string(&mode).unwrap();
        let decoded: Mode = serde_json::from_str(&json).unwrap();
        assert_eq!(mode, decoded);
    }
}

#[test]
fn position_and_range_roundtrip() {
    let pos = Position::from_line_col(12, 34);
    let json = serde_json::to_string(&pos).unwrap();
    let decoded: Position = serde_json::from_str(&json).unwrap();
    assert_eq!(pos, decoded);

    let range = Range::new(Position::from_line_col(1, 2), Position::from_line_col(3, 4));
    let json = serde_json::to_string(&range).unwrap();
    let decoded: Range = serde_json::from_str(&json).unwrap();
    assert_eq!(range, decoded);
}

macro_rules! roundtrip_id {
    ($ty:ty, $value:expr) => {{
        let id = <$ty>::new($value);
        let json = serde_json::to_string(&id).unwrap();
        let decoded: $ty = serde_json::from_str(&json).unwrap();
        assert_eq!(id, decoded, "round-trip failed for {}", stringify!($ty));
    }};
}

#[test]
fn id_newtypes_roundtrip() {
    roundtrip_id!(BufferId, 1);
    roundtrip_id!(WindowId, 2);
    roundtrip_id!(TabpageId, 3);
    roundtrip_id!(ServerId, 4);
    roundtrip_id!(ProcessId, 5);
    roundtrip_id!(TimerId, 6);
    roundtrip_id!(RequestId, 7);
}

#[test]
fn color_roundtrip() {
    let colors = vec![Color::Default, Color::Rgb(0, 128, 255), Color::Indexed(8)];
    for color in colors {
        let json = serde_json::to_string(&color).unwrap();
        let decoded: Color = serde_json::from_str(&json).unwrap();
        assert_eq!(color, decoded);
    }
}

#[test]
fn cell_and_attributes_roundtrip() {
    let attrs = CellAttributes::BOLD | CellAttributes::ITALIC | CellAttributes::UNDERLINE;
    let json = serde_json::to_string(&attrs).unwrap();
    let decoded: CellAttributes = serde_json::from_str(&json).unwrap();
    assert_eq!(attrs, decoded);

    let cell = Cell {
        ch: 'x',
        fg: Color::Rgb(255, 0, 0),
        bg: Color::Indexed(0),
        attrs: CellAttributes::REVERSE,
    };
    let json = serde_json::to_string(&cell).unwrap();
    let decoded: Cell = serde_json::from_str(&json).unwrap();
    assert_eq!(cell, decoded);
}

#[test]
fn highlight_group_roundtrip() {
    let groups = vec![
        HighlightGroup::Normal,
        HighlightGroup::CursorLine,
        HighlightGroup::Visual,
        HighlightGroup::Comment,
        HighlightGroup::Function,
        HighlightGroup::Todo,
    ];
    for group in groups {
        let json = serde_json::to_string(&group).unwrap();
        let decoded: HighlightGroup = serde_json::from_str(&json).unwrap();
        assert_eq!(group, decoded);
    }
}

#[test]
fn diagnostic_structs_roundtrip() {
    let hover = crate::Hover {
        contents: "hello".into(),
        range: Some(Range::new(
            Position::from_line_col(0, 0),
            Position::from_line_col(0, 5),
        )),
    };
    let json = serde_json::to_string(&hover).unwrap();
    let decoded: crate::Hover = serde_json::from_str(&json).unwrap();
    assert_eq!(hover, decoded);

    let location = Location {
        uri: "file:///tmp/foo.rs".into(),
        range: Range::new(Position::from_line_col(1, 2), Position::from_line_col(3, 4)),
    };
    let json = serde_json::to_string(&location).unwrap();
    let decoded: Location = serde_json::from_str(&json).unwrap();
    assert_eq!(location, decoded);

    let edit = TextEdit {
        range: Range::new(Position::from_line_col(0, 0), Position::from_line_col(0, 3)),
        new_text: "replacement".into(),
    };
    let json = serde_json::to_string(&edit).unwrap();
    let decoded: TextEdit = serde_json::from_str(&json).unwrap();
    assert_eq!(edit, decoded);

    let item = TextDocumentItem {
        uri: "file:///tmp/foo.rs".into(),
        language_id: "rust".into(),
        version: 42,
        text: "fn main() {}".into(),
    };
    let json = serde_json::to_string(&item).unwrap();
    let decoded: TextDocumentItem = serde_json::from_str(&json).unwrap();
    assert_eq!(item, decoded);
}

#[test]
fn workspace_edit_roundtrip() {
    let mut edit = WorkspaceEdit {
        changes: std::collections::HashMap::new(),
        document_changes: vec![
            DocumentChange::Create {
                uri: "file:///tmp/new.rs".into(),
                text: Some("fn main() {}".into()),
            },
            DocumentChange::Rename {
                old_uri: "file:///tmp/old.rs".into(),
                new_uri: "file:///tmp/new.rs".into(),
            },
            DocumentChange::Delete {
                uri: "file:///tmp/old.rs".into(),
            },
        ],
    };
    edit.changes.insert(
        "file:///tmp/foo.rs".into(),
        vec![TextEdit {
            range: Range::new(Position::from_line_col(0, 0), Position::from_line_col(0, 1)),
            new_text: "x".into(),
        }],
    );
    let json = serde_json::to_string(&edit).unwrap();
    let decoded: WorkspaceEdit = serde_json::from_str(&json).unwrap();
    assert_eq!(edit, decoded);
}
