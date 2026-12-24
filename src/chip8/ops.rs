use super::*;

impl Chip8 {
    pub(super) fn execute(&mut self, opcode: Opcode) -> Result<(), EmuError> {
        let y = opcode.y as usize;
        let x = opcode.x as usize;
        match opcode.op {
            0x0 => self.op_00xx(&opcode)?,
            0x1 => self.pc = opcode.nnn as usize,
            0x2 => self.op_2nnn(&opcode)?,
            0x3 => self.skip_if(self.v[x] == opcode.nn),
            0x4 => self.skip_if(self.v[x] != opcode.nn),
            0x5 if opcode.n == 0 => self.skip_if(self.v[x] == self.v[y]),
            0x6 => self.v[x] = opcode.nn,
            0x7 => self.v[x] = self.v[x].wrapping_add(opcode.nn),
            0x8 => self.op_8xxx(&opcode)?,
            0x9 if opcode.n == 0 => self.skip_if(self.v[x] != self.v[y]),
            0xA => self.i = opcode.nnn,
            0xB => self.op_bnnn(&opcode)?,
            0xC => self.op_cxnn(&opcode)?,
            0xD => self.op_dxyn(&opcode)?,
            0xE => self.op_exxx(&opcode)?,
            0xF => self.op_fxxx(&opcode)?,
            _ => return Err(self.unknown(&opcode)),
        }

        Ok(())
    }

    fn skip_if(&mut self, condition: bool) {
        if condition {
            self.pc += 2;
        }
    }

    fn op_exxx(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        match opcode.nn {
            0x9E => {
                let key = (self.v[x] & 0xF) as usize;
                self.skip_if(self.keys[key]);
            }
            0xA1 => {
                let key = (self.v[x] & 0xF) as usize;
                self.skip_if(!self.keys[key])
            }
            _ => return Err(self.unknown(opcode)),
        }

        Ok(())
    }

    fn op_dxyn(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        let y = opcode.y as usize;

        if self.quirks.display_wait && !self.vblank {
            self.pc -= 2;
            return Ok(());
        }

        self.draw(x, y, opcode.n as usize)?;
        self.vblank = false;

        Ok(())
    }

    fn op_cxnn(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        let random: u8 = rand::random();
        self.v[x] = random & opcode.nn;

        Ok(())
    }

    fn op_bnnn(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        let reg = if self.quirks.jumping { x } else { 0 };
        self.pc = (self.v[reg] as usize + opcode.nnn as usize) & 0xFFF;

        Ok(())
    }

    fn op_2nnn(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        self.push(self.pc as u16)?;
        self.pc = opcode.nnn as usize;

        Ok(())
    }

    fn op_00xx(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        match opcode.nnn {
            0x0E0 => {
                self.screen = [false; SCREEN_WIDTH * SCREEN_HEIGHT];
                self.draw_flag = true;
            }
            0x0EE => self.pc = self.pop()? as usize,
            _ => return Err(self.unknown(opcode)),
        }

        Ok(())
    }

    fn op_fxxx(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let x = opcode.x as usize;
        match opcode.nn {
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
            _ => return Err(self.unknown(opcode)),
        }

        Ok(())
    }

    fn op_8xxx(&mut self, opcode: &Opcode) -> Result<(), EmuError> {
        let y = opcode.y as usize;
        let x = opcode.x as usize;
        match opcode.n {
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
            _ => return Err(self.unknown(opcode)),
        }

        Ok(())
    }
}
