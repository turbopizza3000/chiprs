use super::*;

impl Chip8 {
    pub(super) fn execute(&mut self, opcode: Opcode) -> Result<(), EmuError> {
        let y = opcode.y as usize;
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
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }
            0x6 => self.v[x] = opcode.nn,
            0x7 => self.v[x] = self.v[x].wrapping_add(opcode.nn),
            0x8 => match opcode.n {
                0x0 => self.v[x] = self.v[y],
                0x1 => {
                    self.v[x] |= self.v[y];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x2 => {
                    self.v[x] &= self.v[y];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x3 => {
                    self.v[x] ^= self.v[y];
                    if self.quirks.vf_reset {
                        self.v[0xF] = 0
                    }
                }
                0x4 => {
                    let (sum, carry) = self.v[x].overflowing_add(self.v[y]);

                    self.v[x] = sum;
                    self.v[0xF] = carry as u8;
                }
                0x5 => {
                    let (diff, borrow) = self.v[x].overflowing_sub(self.v[y]);
                    self.v[x] = diff;
                    self.v[0xF] = !borrow as u8;
                }
                0x6 => {
                    let val = if self.quirks.shifting {
                        self.v[x]
                    } else {
                        self.v[y]
                    };
                    self.v[x] = val >> 1;
                    self.v[0xF] = val & 1;
                }
                0x7 => {
                    let (diff, borrow) = self.v[y].overflowing_sub(self.v[x]);
                    self.v[x] = diff;
                    self.v[0xF] = !borrow as u8;
                }
                0xE => {
                    let val = if self.quirks.shifting {
                        self.v[x]
                    } else {
                        self.v[y]
                    };
                    self.v[x] = val << 1;
                    self.v[0xF] = (val >> 7) & 1;
                }
                _ => return Err(self.unknown(&opcode)),
            },
            0x9 => {
                if self.v[x] != self.v[y] {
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

                self.draw(x, y, opcode.n as usize)?;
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
}
