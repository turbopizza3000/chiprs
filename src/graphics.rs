use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};

const ON_COLOR: u32 = 0x222222;
const OFF_COLOR: u32 = 0xE8E4D0;

struct Display {
    window: Window,
    buffer: Vec<u32>,
}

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
