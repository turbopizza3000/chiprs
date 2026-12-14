const RAM_SIZE: usize = 4096;
pub const SCREEN_HEIGHT: usize = 32;
pub const SCREEN_WIDTH: usize = 64;
const NUM_REG: usize = 16;
const NUM_KEYS: usize = 16;
const STACK_SIZE: usize = 16;

pub struct Chip8 {
    ram: [u8; RAM_SIZE],
    stack: [u16; STACK_SIZE],
    pc: usize,
    sp: usize,
    i: u16,
    v: [u8; NUM_REG],
    pub screen: [bool; SCREEN_HEIGHT * SCREEN_WIDTH],
    delay_timer: u8,
    pub sound_timer: u8,
    pub keys: [bool; NUM_KEYS],
}

struct Opcode {
    op: u8,
    x: u8,
    y: u8,
    n: u8,
    nn: u8,
    nnn: u16,
}
