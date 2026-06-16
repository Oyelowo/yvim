/// 6-level color cube values used in the ANSI 256-color palette.
///
/// These correspond to the intensity levels in the 6×6×6 color cube
/// (indices 16–231).
pub const CUBE_6: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// 16 standard ANSI colors as RGB tuples.
///
/// Indices 0–15 of the ANSI 256-color palette.
pub const ANSI_16: [(u8, u8, u8); 16] = [
    (0, 0, 0),       // Black
    (128, 0, 0),     // DarkRed
    (0, 128, 0),     // DarkGreen
    (128, 128, 0),   // DarkYellow
    (0, 0, 128),     // DarkBlue
    (128, 0, 128),   // DarkMagenta
    (0, 128, 128),   // DarkCyan
    (192, 192, 192), // LightGray
    (128, 128, 128), // DarkGray
    (255, 0, 0),     // Red
    (0, 255, 0),     // Green
    (255, 255, 0),   // Yellow
    (0, 0, 255),     // Blue
    (255, 0, 255),   // Magenta
    (0, 255, 255),   // Cyan
    (255, 255, 255), // White
];
