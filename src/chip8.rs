/// Total addressable RAM in bytes.
const RAM_SIZE: usize = 4096;
/// Screen size in pixels.
pub const SCREEN_HEIGHT: usize = 32;
pub const SCREEN_WIDTH: usize = 64;
/// Number of general-purpose registers (V0..=VF).
const NUM_REG: usize = 16;
/// Number of keys on the hex keypad (0x0..=0xF).
const NUM_KEYS: usize = 16;
/// Maximum call depth.
const STACK_SIZE: usize = 16;

mod error;
mod font;
mod ops;
mod quirks;

pub use error::EmuError;
use font::{FONT, FONT_SIZE, FONT_START};
pub use quirks::Quirks;

pub struct Chip8 {
    ram: [u8; RAM_SIZE],
    rom: Vec<u8>,
    stack: [u16; STACK_SIZE],
    /// Program counter. Already advanced past the current instruction while it executes.
    pc: usize,
    /// Stack pointer: number of return addresses currently on the stack.
    sp: usize,
    /// Index register, used as a memory address by DXYN, FX33, FX55 and FX65.
    i: u16,
    /// General-purpose registers. VF doubles as the flag register.
    v: [u8; NUM_REG],
    /// One bool per pixel, row-major. `true` means the pixel is on.
    pub screen: [bool; SCREEN_HEIGHT * SCREEN_WIDTH],
    delay_timer: u8,
    /// Counts down at 60 Hz; the frontend should beep while it is above zero.
    pub sound_timer: u8,
    /// Current state of the hex keypad. Set by the frontend.
    pub keys: [bool; NUM_KEYS],
    /// Set whenever the screen changes; the frontend clears it after redrawing.
    pub draw_flag: bool,
    quirks: Quirks,
    /// Set by `tick_timers`; DXYN waits for it when `display_wait` is on.
    vblank: bool,
    /// Key captured by FX0A while waiting for it to be released.
    wait_key: Option<u8>,
}

struct Opcode {
    raw: u16,
    op: u8,
    x: u8,
    y: u8,
    n: u8,
    nn: u8,
    nnn: u16,
}

impl Chip8 {
    pub fn new(quirks: Quirks) -> Self {
        let mut chip = Chip8 {
            ram: [0; RAM_SIZE],
            rom: Vec::new(),
            stack: [0; STACK_SIZE],
            pc: 0x200,
            sp: 0,
            i: 0,
            v: [0; NUM_REG],
            screen: [false; SCREEN_HEIGHT * SCREEN_WIDTH],
            delay_timer: 0,
            sound_timer: 0,
            keys: [false; NUM_KEYS],
            draw_flag: false,
            vblank: false,
            quirks,
            wait_key: None,
        };

        chip.ram[FONT_START..FONT_START + FONT.len()].copy_from_slice(&FONT);
        chip
    }

    /// Returns `address` if it is inside RAM, otherwise `EmuError::OutOfBounds`.
    fn check_addr(&self, address: usize) -> Result<usize, EmuError> {
        if address < RAM_SIZE {
            Ok(address)
        } else {
            Err(EmuError::OutOfBounds { addr: address })
        }
    }

    /// Builds an `UnknownOpcode` error. `pc` has already advanced, so subtract 2.
    fn unknown(&self, opcode: &Opcode) -> EmuError {
        EmuError::UnknownOpcode {
            raw: opcode.raw,
            pc: self.pc - 2,
        }
    }

    fn push(&mut self, val: u16) -> Result<(), EmuError> {
        if self.sp >= STACK_SIZE {
            return Err(EmuError::StackOverflow);
        }
        self.stack[self.sp] = val;
        self.sp += 1;
        Ok(())
    }

    fn pop(&mut self) -> Result<u16, EmuError> {
        if self.sp == 0 {
            return Err(EmuError::StackUnderflow);
        }
        self.sp -= 1;
        Ok(self.stack[self.sp])
    }

    /// Reads the next two bytes (big-endian) and advances `pc` by 2.
    fn fetch(&mut self) -> Result<u16, EmuError> {
        let high = self.check_addr(self.pc)?;
        let low = self.check_addr(self.pc + 1)?;
        let raw = (self.ram[high] as u16) << 8 | self.ram[low] as u16;
        self.pc += 2;

        Ok(raw)
    }

    /// Splits a raw opcode into its nibbles and fields:
    /// `op` (top nibble), `x`, `y`, `n` (low nibble), `nn` (low byte), `nnn` (low 12 bits).
    fn decode(raw: u16) -> Opcode {
        Opcode {
            raw,
            op: ((raw & 0xF000) >> 12) as u8,
            x: ((raw & 0x0F00) >> 8) as u8,
            y: ((raw & 0x00F0) >> 4) as u8,
            n: (raw & 0x000F) as u8,
            nn: (raw & 0x00FF) as u8,
            nnn: raw & 0x0FFF,
        }
    }

    /// Copies a ROM into RAM at 0x200 and points `pc` at it.
    /// Fails if the ROM does not fit.
    pub fn load_rom(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > RAM_SIZE - 0x200 {
            return Err("ROM too large".to_string());
        }

        self.rom.clear();
        self.rom.extend_from_slice(bytes);
        self.ram[0x200..0x200 + bytes.len()].copy_from_slice(bytes);
        self.pc = 0x200;

        Ok(())
    }

    /// Restores the initial machine state and reloads the most recently loaded ROM.
    pub fn reset(&mut self) {
        self.ram = [0; RAM_SIZE];
        self.ram[FONT_START..FONT_START + FONT.len()].copy_from_slice(&FONT);
        self.ram[0x200..0x200 + self.rom.len()].copy_from_slice(&self.rom);

        self.stack = [0; STACK_SIZE];
        self.pc = 0x200;
        self.sp = 0;
        self.i = 0;
        self.v = [0; NUM_REG];
        self.screen = [false; SCREEN_HEIGHT * SCREEN_WIDTH];
        self.delay_timer = 0;
        self.sound_timer = 0;
        self.keys = [false; NUM_KEYS];
        self.draw_flag = true;
        self.vblank = false;
        self.wait_key = None;
    }

    /// DXYN: XORs an 8-pixel-wide, `n`-row sprite from memory at `I` onto the screen.
    /// VF is set to 1 if any pixel was turned off (collision).
    fn draw(&mut self, x: usize, y: usize, n: usize) -> Result<(), EmuError> {
        if n > 0 {
            self.check_addr(self.i as usize + n - 1)?;
        }

        // The starting position always wraps; only the rest of the sprite is
        // affected by the clipping quirk.
        let vx = self.v[x] as usize % SCREEN_WIDTH;
        let vy = self.v[y] as usize % SCREEN_HEIGHT;

        self.v[0xF] = 0;

        for row in 0..n {
            let mut py = vy + row;

            // Clipping on: stop at the edge. Off: wrap around to the other side.
            if py >= SCREEN_HEIGHT {
                if self.quirks.clipping {
                    break;
                }
                py %= SCREEN_HEIGHT;
            }

            let addr = self.check_addr(self.i as usize + row)?;
            let sprite_byte = self.ram[addr];

            for col in 0..8 {
                let mut px = vx + col;
                if px >= SCREEN_WIDTH {
                    if self.quirks.clipping {
                        break;
                    }
                    px %= SCREEN_WIDTH;
                }

                if sprite_byte & (0x80 >> col) != 0 {
                    let idx = py * SCREEN_WIDTH + px;
                    if self.screen[idx] {
                        self.v[0xF] = 1;
                    }
                    self.screen[idx] ^= true;
                }
            }
        }

        self.draw_flag = true;
        Ok(())
    }

    /// Counts both timers down by one. Call this at 60 Hz, independent of CPU speed.
    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }

        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }

        // Opens the gate for one DXYN when display_wait is on.
        self.vblank = true;
    }

    /// Fetches, decodes and executes one instruction.
    pub fn step(&mut self) -> Result<(), EmuError> {
        let raw: u16 = self.fetch()?;
        let opcode = Self::decode(raw);

        self.execute(opcode)
    }
}

mod rom_tests;
#[cfg(test)]
mod tests;
