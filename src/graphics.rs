//! Window, rendering and keyboard input (minifb).
use crate::chip8::{SCREEN_HEIGHT, SCREEN_WIDTH};
use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};

/// Pixel colors: dark pixels on a light background.
const ON_COLOR: u32 = 0x222222;
const OFF_COLOR: u32 = 0xE8E4D0;

/// The emulator window and its pixel buffer.
pub struct Display {
    window: Window,
    /// The buffer is 64x32; minifb scales it up to the window size.
    buffer: Vec<u32>,
}

/// Maps keyboard keys to CHIP-8 hex keys, laid out as:
/// 1 2 3 4 -> 1 2 3 C, Q W E R -> 4 5 6 D, A S D F -> 7 8 9 E, Z X C V -> A 0 B F.
const KEY_MAP: [(Key, usize); 16] = [
    (Key::Key1, 0x1),
    (Key::Key2, 0x2),
    (Key::Key3, 0x3),
    (Key::Key4, 0xC),
    (Key::Q, 0x4),
    (Key::W, 0x5),
    (Key::E, 0x6),
    (Key::R, 0xD),
    (Key::A, 0x7),
    (Key::S, 0x8),
    (Key::D, 0x9),
    (Key::F, 0xE),
    (Key::Z, 0xA),
    (Key::X, 0x0),
    (Key::C, 0xB),
    (Key::V, 0xF),
];

#[cfg(target_os = "windows")]
fn set_window_icon(window: &mut Window) {
    use std::os::windows::ffi::OsStrExt;

    let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets").join("icon.ico")))
    else {
        return;
    };

    if !path.is_file() {
        eprintln!("window icon not found at {}", path.display());
        return;
    }

    // NUL-terminated UTF-16. `wide` must stay alive until set_icon returns.
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    window.set_icon(minifb::Icon::Path(wide.as_ptr()));
}

impl Display {
    pub fn new() -> Result<Self, minifb::Error> {
        let mut window = Window::new(
            "CHIP-8",
            SCREEN_WIDTH,
            SCREEN_HEIGHT,
            WindowOptions {
                resize: true,
                scale: Scale::X16,
                scale_mode: ScaleMode::AspectRatioStretch,
                ..WindowOptions::default()
            },
        )?;
        window.set_target_fps(60);

        #[cfg(target_os = "windows")]
        set_window_icon(&mut window);

        Ok(Self {
            window,
            buffer: vec![OFF_COLOR; SCREEN_WIDTH * SCREEN_HEIGHT],
        })
    }

    /// Returns true if the key P is down
    pub fn pause_key_held(&self) -> bool {
        self.window.is_key_down(Key::P)
    }

    /// Returns true if the reset key F1 is down.
    pub fn reset_key_held(&self) -> bool {
        self.window.is_key_down(Key::F1)
    }

    /// Open while the window exists and Escape has not been pressed.
    pub fn is_open(&self) -> bool {
        self.window.is_open() && !self.window.is_key_down(Key::Escape)
    }

    /// Copies the current key state into the CHIP-8 keypad.
    pub fn update_keys(&self, keys: &mut [bool; 16]) {
        for (kb_key, chip_key) in KEY_MAP {
            keys[chip_key] = self.window.is_key_down(kb_key);
        }
    }

    /// Rebuilds the pixel buffer from the CHIP-8 screen. Call `present` to show it.
    pub fn render(&mut self, screen: &[bool]) {
        for (pixel, &on) in self.buffer.iter_mut().zip(screen) {
            *pixel = if on { ON_COLOR } else { OFF_COLOR };
        }
    }

    /// Pushes the buffer to the window and processes events. Call every frame,
    /// even when nothing was drawn, or the window stops responding.
    pub fn present(&mut self) {
        self.window
            .update_with_buffer(&self.buffer, SCREEN_WIDTH, SCREEN_HEIGHT)
            .unwrap();
    }
}
