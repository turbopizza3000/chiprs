const RAM_SIZE: usize = 4096;
pub const SCREEN_HEIGHT: usize = 32;
pub const SCREEN_WIDTH: usize = 64;
const NUM_REG: usize = 16;
const NUM_KEYS: usize = 16;
const STACK_SIZE: usize = 16;

const FONT_START: usize = 0x050;
const FONT_SIZE: usize = 5; //bytes per glyph

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, //0
    0x20, 0x60, 0x20, 0x20, 0x70, //1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, //2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, //3
    0x90, 0x90, 0xF0, 0x10, 0x10, //4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, //5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, //6
    0xF0, 0x10, 0x20, 0x40, 0x40, //7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, //8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, //9
    0xF0, 0x90, 0xF0, 0x90, 0x90, //A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, //B
    0xF0, 0x80, 0x80, 0x80, 0xF0, //C
    0xE0, 0x90, 0x90, 0x90, 0xE0, //D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, //E
    0xF0, 0x80, 0xF0, 0x80, 0x80, //F
];

#[derive(Debug, thiserror::Error)]
pub enum EmuError {
    #[error("unknown opcode {raw:#06x} at pc={pc:#05x}")]
    UnknownOpcode { raw: u16, pc: usize },
    #[error("stack overflow")]
    StackOverflow,
    #[error("stack underflow")]
    StackUnderflow,
    #[error("address {addr:#06x} out of bounds")]
    OutOfBounds { addr: usize },
}

pub struct Quirks {
    pub vf_reset: bool,
    pub increment_i: bool,
    pub display_wait: bool,
    pub clipping: bool,
    pub shifting: bool,
    pub jumping: bool,
}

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

    fn execute(&mut self, opcode: Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        match opcode.op {
            0x0 => match opcode.nnn {
                0x0E0 => {
                    self.screen = [false; SCREEN_WIDTH * SCREEN_HEIGHT];
                    self.draw_flag = true;
                }
                0x0EE => self.pc = self.pop()? as usize,
                _ => return Err(self.unknown(&opcode)),
            },
            0x1 => self.pc = opcode.nnn as usize,
            0x2 => {
                self.push(self.pc as u16)?;
                self.pc = opcode.nnn as usize;
            }
            0x3 => {
                if self.v[x] == opcode.nn {
                    self.pc += 2;
                }
            }
            0x4 => {
                if self.v[x] != opcode.nn {
                    self.pc += 2;
                }
            }
            0x5 => {
                if self.v[x] == self.v[opcode.y as usize] {
                    self.pc += 2;
                }
            }
            0x6 => self.v[x] = opcode.nn,
            0x7 => self.v[x] = self.v[x].wrapping_add(opcode.nn),
            0x8 => match opcode.n {
                0x0 => self.v[x] = self.v[opcode.y as usize],
                0x1 => {
                    self.v[x] |= self.v[opcode.y as usize];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x2 => {
                    self.v[x] &= self.v[opcode.y as usize];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x3 => {
                    self.v[x] ^= self.v[opcode.y as usize];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x4 => {
                    let (sum, carry) = self.v[x].overflowing_add(self.v[opcode.y as usize]);

                    self.v[x] = sum;
                    self.v[0xF] = carry as u8;
                }
                0x5 => {
                    let (diff, borrow) = self.v[x].overflowing_sub(self.v[opcode.y as usize]);
                    self.v[x] = diff;
                    self.v[0xF] = !borrow as u8;
                }
                0x6 => {
                    let val = if self.quirks.shifting {
                        self.v[x]
                    } else {
                        self.v[opcode.y as usize]
                    };
                    self.v[x] = val >> 1;
                    self.v[0xF] = val & 1;
                }
                0x7 => {
                    let (diff, borrow) = self.v[opcode.y as usize].overflowing_sub(self.v[x]);
                    self.v[x] = diff;
                    self.v[0xF] = !borrow as u8;
                }
                0xE => {
                    let val = if self.quirks.shifting {
                        self.v[x]
                    } else {
                        self.v[opcode.y as usize]
                    };
                    self.v[x] = val << 1;
                    self.v[0xF] = (val >> 7) & 1;
                }
                _ => return Err(self.unknown(&opcode)),
            },
            0x9 => {
                if self.v[x] != self.v[opcode.y as usize] {
                    self.pc += 2;
                }
            }
            0xA => self.i = opcode.nnn,
            0xB => {
                if self.quirks.jumping {
                    self.pc = (self.v[x] as usize + opcode.nnn as usize) & 0xFFF;
                } else {
                    self.pc = (self.v[0x0] as usize + opcode.nnn as usize) & 0xFFF;
                }
            }
            0xC => {
                let random: u8 = rand::random();
                self.v[x] = random & opcode.nn;
            }
            0xD => {
                if self.quirks.display_wait && !self.vblank {
                    self.pc -= 2;
                    return Ok(());
                }

                self.draw(x, opcode.y as usize, opcode.n as usize)?;
                self.vblank = false;
            }
            0xE => match opcode.nn {
                0x9E => {
                    let key = (self.v[x] & 0xF) as usize;
                    if self.keys[key] {
                        self.pc += 2;
                    }
                }
                0xA1 => {
                    let key = (self.v[x] & 0xF) as usize;
                    if !self.keys[key] {
                        self.pc += 2;
                    }
                }
                _ => return Err(self.unknown(&opcode)),
            },
            0xF => match opcode.nn {
                0x07 => {
                    self.v[x] = self.delay_timer;
                }
                0x0A => match self.wait_key {
                    None => {
                        self.wait_key = self.keys.iter().position(|&d| d).map(|k| k as u8);
                        self.pc -= 2;
                    }
                    Some(k) if self.keys[k as usize] => {
                        self.pc -= 2;
                    }
                    Some(k) => {
                        self.v[x] = k;
                        self.wait_key = None;
                    }
                },
                0x15 => self.delay_timer = self.v[x],
                0x18 => self.sound_timer = self.v[x],
                0x1E => self.i = self.i.wrapping_add(self.v[x] as u16),
                0x29 => {
                    let digit = (self.v[x] & 0xF) as u16;
                    self.i = FONT_START as u16 + digit * FONT_SIZE as u16;
                }
                0x33 => {
                    let value = self.v[x];
                    let i = self.i as usize;
                    let a0 = self.check_addr(i)?;
                    let a1 = self.check_addr(i + 1)?;
                    let a2 = self.check_addr(i + 2)?;

                    self.ram[a0] = value / 100;
                    self.ram[a1] = (value / 10) % 10;
                    self.ram[a2] = value % 10;
                }
                0x55 => {
                    self.check_addr(self.i as usize + x)?;

                    for idx in 0..=x {
                        let a = self.check_addr(self.i as usize + idx)?;
                        self.ram[a] = self.v[idx];
                    }

                    if self.quirks.increment_i {
                        self.i = self.i.wrapping_add(x as u16 + 1);
                    }
                }
                0x65 => {
                    self.check_addr(self.i as usize + x)?;

                    for idx in 0..=x {
                        let a = self.check_addr(self.i as usize + idx)?;
                        self.v[idx] = self.ram[a];
                    }

                    if self.quirks.increment_i {
                        self.i = self.i.wrapping_add(x as u16 + 1);
                    }
                }
                _ => return Err(self.unknown(&opcode)),
            },
            _ => return Err(self.unknown(&opcode)),
        }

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
