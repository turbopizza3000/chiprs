const RAM_SIZE: usize = 4096;
pub const SCREEN_HEIGHT: usize = 32;
pub const SCREEN_WIDTH: usize = 64;
const NUM_REG: usize = 16;
const NUM_KEYS: usize = 16;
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
    stack: [u16; STACK_SIZE],
    pc: usize,
    sp: usize,
    i: u16,
    v: [u8; NUM_REG],
    pub screen: [bool; SCREEN_HEIGHT * SCREEN_WIDTH],
    delay_timer: u8,
    pub sound_timer: u8,
    pub keys: [bool; NUM_KEYS],
    pub draw_flag: bool,
    quirks: Quirks,
    vblank: bool,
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

    fn check_addr(&self, address: usize) -> Result<usize, EmuError> {
        if address < RAM_SIZE {
            Ok(address)
        } else {
            Err(EmuError::OutOfBounds { addr: address })
        }
    }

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

    fn fetch(&mut self) -> Result<u16, EmuError> {
        let high = self.check_addr(self.pc)?;
        let low = self.check_addr(self.pc + 1)?;
        let raw = (self.ram[high] as u16) << 8 | self.ram[low] as u16;
        self.pc += 2;

        Ok(raw)
    }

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

    pub fn load_rom(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > RAM_SIZE - 0x200 {
            return Err("ROM too large".to_string());
        }

        self.ram[0x200..0x200 + bytes.len()].copy_from_slice(bytes);
        self.pc = 0x200;

        Ok(())
    }

    fn draw(&mut self, x: usize, y: usize, n: usize) -> Result<(), EmuError> {
        if n > 0 {
            self.check_addr(self.i as usize + n - 1)?;
        }

        let vx = self.v[x] as usize % SCREEN_WIDTH;
        let vy = self.v[y] as usize % SCREEN_HEIGHT;

        self.v[0xF] = 0;

        for row in 0..n {
            let mut py = vy + row;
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

    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }

        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }

        self.vblank = true;
    }

    pub fn step(&mut self) -> Result<(), EmuError> {
        let raw: u16 = self.fetch()?;
        let opcode = Self::decode(raw);

        self.execute(opcode)
    }
}

#[cfg(test)]
mod tests;
