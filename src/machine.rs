use anyhow::Result;

use crate::buzzer::Buzzer;

pub struct Chip8Machine {
    pub ram: [u8; 4096],

    pub registers: [u8; 16],
    pub register_I: u16,
    pub pc: u16,
    pub sp: u16,
    pub dt: u8, // delay timer
    pub dt_seconds: f64, // delay timer in double
    pub st: u8, // sound timer
    pub st_seconds: f64, // sound timer in double
    pub need_new_key_in_Vx: Option<usize>,
    pub new_key_pressed: bool,
    pub new_key_released: bool,

    pub gram: [u8; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
    pub keys: [bool; 16],
    pub remaining_dt: f64,

    pub buzzer: Buzzer,
}

impl Chip8Machine {
    pub const SCREEN_WIDTH: usize = 64;
    pub const SCREEN_HEIGHT: usize = 32;
    pub const CYCLES_PER_SECOND: usize = 700;
    pub const TIMER_STEP_PER_SECOND: usize = 60;
    const STACK_START: usize = 0xEA0;

    pub fn new(rom_bytes: &[u8]) -> Result<Self> {
        let mut ram = [0; 4096];

        let characters: [u8; 80] = [
            0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
            0x20, 0x60, 0x20, 0x20, 0x70, // 1
            0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
            0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
            0x90, 0x90, 0xF0, 0x10, 0x10, // 4
            0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
            0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
            0xF0, 0x10, 0x20, 0x40, 0x40, // 7
            0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
            0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
            0xF0, 0x90, 0xF0, 0x90, 0x90, // A
            0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
            0xF0, 0x80, 0x80, 0x80, 0xF0, // C
            0xE0, 0x90, 0x90, 0x90, 0xE0, // D
            0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
            0xF0, 0x80, 0xF0, 0x80, 0x80  // F
        ];
        ram[0x50..0x50 + characters.len()].copy_from_slice(&characters);

        if rom_bytes.len() > 4096 - 0x200 {
            anyhow::bail!("ROM is too large to fit in memory.");
        }
        ram[0x200..0x200 + rom_bytes.len()].copy_from_slice(rom_bytes);
        Ok(Chip8Machine {
            ram: ram,
            registers: [0; 16],
            register_I: 0,
            pc: 0x200,
            sp: 0,
            dt: 0,
            dt_seconds: 0.0,
            st: 0,
            st_seconds: 0.0,
            need_new_key_in_Vx: None,
            new_key_pressed: false,
            new_key_released: false,
            gram: [0; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
            keys: [false; 16],
            remaining_dt: 0.0,
            buzzer: Buzzer::new(),
        })
    }
    pub fn run_frame(&mut self, dt: f64) -> Result<()> {
        self.remaining_dt += dt;

        let remaining_cycles = (self.remaining_dt * Self::CYCLES_PER_SECOND as f64).floor() as usize;
        self.remaining_dt -= remaining_cycles as f64 / Self::CYCLES_PER_SECOND as f64;

        for _ in 0..remaining_cycles {
            self.run_cycle()?;
        }

        Ok(())
    }

    fn run_cycle(&mut self) -> Result<()> {
        self.dt_seconds = (self.dt_seconds - 1.0 / Self::CYCLES_PER_SECOND as f64).max(0.0);
        self.st_seconds = (self.st_seconds - 1.0 / Self::CYCLES_PER_SECOND as f64).max(0.0);
        self.dt = (self.dt_seconds * Self::TIMER_STEP_PER_SECOND as f64).ceil() as u8;
        self.st = (self.st_seconds * Self::TIMER_STEP_PER_SECOND as f64).ceil() as u8;
        
        if self.st == 0 {
            self.buzzer.set_playing(false);
        }

        if let Some(x) = self.need_new_key_in_Vx {
            if self.new_key_released {
                for key in 0..16 {
                    if self.keys[key] {
                        self.registers[x] = key as u8;
                        self.keys[key] = false;
                        self.need_new_key_in_Vx = None;
                        self.new_key_pressed = false;
                        self.new_key_released = false;
                        self.pc += 2;
                        break;
                    }
                }
            }
            return Ok(());
        }
        
        let opcode = (self.ram[self.pc as usize] as u16) << 8 | self.ram[self.pc as usize + 1] as u16;
        match opcode & 0xF000 {
            0x0000 => match opcode & 0x00FF {
                0x00E0 => {
                    // CLS
                    self.gram = [0; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8];
                }
                0x00EE => {
                    // RET
                    if self.sp == 0 {
                        anyhow::bail!("Stack underflow.");
                    }
                    self.sp -= 1;
                    let sp_addr = Self::STACK_START + (self.sp as usize * 2);
                    self.pc = self.ram[sp_addr] as u16 | ((self.ram[sp_addr + 1] as u16) << 8);
                }
                _ => {
                    anyhow::bail!("Unknown opcode: {:04X}", opcode);
                }
            },
            0x1000 => {
                // JP addr
                let addr = opcode & 0x0FFF;
                self.pc = addr;
                return Ok(());
            },
            0x2000 => {
                // CALL addr
                if self.sp >= 16 {
                    anyhow::bail!("Stack overflow.");
                }
                let sp_addr = Self::STACK_START + (self.sp as usize * 2);
                self.ram[sp_addr] = (self.pc & 0x00FF) as u8;
                self.ram[sp_addr + 1] = ((self.pc & 0xFF00) >> 8) as u8;
                self.sp += 1;
                let addr = opcode & 0x0FFF;
                self.pc = addr;
                return Ok(());
            },
            0x3000 => {
                // SE Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                if self.registers[x] == byte {
                    self.pc += 2;
                }
            },
            0x4000 => {
                // SNE Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                if self.registers[x] != byte {
                    self.pc += 2;
                }
            },
            0x5000 => {
                match opcode & 0x000F {
                    0x0 => {
                        // SE Vx, Vy
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let y = ((opcode & 0x00F0) >> 4) as usize;
                        if self.registers[x] == self.registers[y] {
                            self.pc += 2;
                        }
                    },
                    _ => {
                        anyhow::bail!("Unknown opcode: {:04X}", opcode);
                    }
                }
            },
            0x6000 => {
                // LD Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                self.registers[x] = byte;
            },
            0x7000 => {
                // ADD Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                self.registers[x] = self.registers[x].wrapping_add(byte);
            },
            0x8000 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let y = ((opcode & 0x00F0) >> 4) as usize;
                match opcode & 0x000F {
                    0x0 => {
                        // LD Vx, Vy
                        self.registers[x] = self.registers[y];
                    },
                    0x1 => {
                        // OR Vx, Vy
                        self.registers[x] |= self.registers[y];
                    },
                    0x2 => {
                        // AND Vx, Vy
                        self.registers[x] &= self.registers[y];
                    },
                    0x3 => {
                        // XOR Vx, Vy
                        self.registers[x] ^= self.registers[y];
                    },
                    0x4 => {
                        // ADD Vx, Vy
                        let (result, carry) = self.registers[x].overflowing_add(self.registers[y]);
                        self.registers[x] = result;
                        self.registers[0xF] = if carry { 1 } else { 0 };
                    },
                    0x5 => {
                        // SUB Vx, Vy
                        let (result, borrow) = self.registers[x].overflowing_sub(self.registers[y]);
                        self.registers[x] = result;
                        self.registers[0xF] = if borrow { 0 } else { 1 };
                    },
                    0x6 => {
                        // SHR Vx {, Vy}
                        let least = self.registers[x] & 1;
                        self.registers[x] >>= 1;
                        self.registers[0xF] = least;
                    },
                    0x7 => {
                        // SUBN Vx, Vy
                        let (result, borrow) = self.registers[y].overflowing_sub(self.registers[x]);
                        self.registers[x] = result;
                        self.registers[0xF] = if borrow { 0 } else { 1 };
                    },
                    0xE => {
                        // SHL Vx {, Vy}
                        let least = (self.registers[x] >> 7) & 1;
                        self.registers[x] <<= 1;
                        self.registers[0xF] = least;
                    },
                    _ => {
                        anyhow::bail!("Unknown opcode: {:04X}", opcode);
                    }
                }
            },
            0x9000 => {
                match opcode & 0x000F {
                    0x0 => {
                        // SNE Vx, Vy
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let y = ((opcode & 0x00F0) >> 4) as usize;
                        if self.registers[x] != self.registers[y] {
                            self.pc += 2;
                        }
                    },
                    _ => {
                        anyhow::bail!("Unknown opcode: {:04X}", opcode);
                    }
                }
            },
            0xA000 => {
                // LD I, addr
                let addr = opcode & 0x0FFF;
                self.register_I = addr;
            },
            0xB000 => {
                // JP V0, addr
                let addr = opcode & 0x0FFF;
                self.pc = addr + self.registers[0] as u16;
                return Ok(());
            },
            0xC000 => {
                // RND Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                let random_byte: u8 = rand::random();
                self.registers[x] = random_byte & byte;
            },
            0xD000 => {
                // DRW Vx, Vy, nibble
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let n = (opcode & 0x000F) as usize;
                self.draw_sprite(x, y, n)?;
            },
            0xE000 => {
                match opcode & 0x00FF {
                    0x9E => {
                        // SKP Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let key = self.registers[x] as usize;
                        if key < 16 && self.keys[key] {
                            self.pc += 2;
                        }
                    },
                    0xA1 => {
                        // SKNP Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let key = self.registers[x] as usize;
                        if key < 16 && self.keys[key] {
                            std::hint::black_box(());
                        } else {
                            self.pc += 2;
                        }
                    },
                    _ => {
                        anyhow::bail!("Unknown opcode: {:04X}", opcode);
                    }
                }
            },
            0xF000 => {
                match opcode & 0x00FF {
                    0x07 => {
                        // LD Vx, DT
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        self.registers[x] = self.dt;
                    },
                    0x0A => {
                        // LD Vx, K
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        self.need_new_key_in_Vx = Some(x);
                        return Ok(());
                    },
                    0x15 => {
                        // LD DT, Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        self.dt = self.registers[x];
                        self.dt_seconds = (self.dt as f64) / (Self::TIMER_STEP_PER_SECOND as f64);
                    },
                    0x18 => {
                        // LD ST, Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        self.st = self.registers[x];
                        self.st_seconds = (self.st as f64) / (Self::TIMER_STEP_PER_SECOND as f64);
                        if self.st > 0 {
                            self.buzzer.set_playing(true);
                        }
                    },
                    0x1E => {
                        // ADD I, Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        self.register_I = self.register_I.wrapping_add(self.registers[x] as u16);
                    },
                    0x29 => {
                        // LD F, Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let digit = self.registers[x] as u16;
                        if digit > 0xF {
                            anyhow::bail!("Invalid digit for LD F, Vx: {}", digit);
                        }
                        self.register_I = 0x50 + digit * 5;
                    },
                    0x33 => {
                        // LD B, Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        let value = self.registers[x];
                        self.ram[self.register_I as usize] = value / 100;
                        self.ram[self.register_I as usize + 1] = (value / 10) % 10;
                        self.ram[self.register_I as usize + 2] = value % 10;
                    },
                    0x55 => {
                        // LD [I], Vx
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        for i in 0..=x {
                            self.ram[(self.register_I as usize + i) % self.ram.len()] = self.registers[i];
                        }
                    },
                    0x65 => {
                        // LD Vx, [I]
                        let x = ((opcode & 0x0F00) >> 8) as usize;
                        for i in 0..=x {
                            self.registers[i] = self.ram[(self.register_I as usize + i) % self.ram.len()];
                        }
                    },
                    _ => {
                        anyhow::bail!("Unknown opcode: {:04X}", opcode);
                    }
                }
            },
            _ => {
                anyhow::bail!("Unknown opcode: {:04X}", opcode);
            },
        }
        self.pc += 2;

        Ok(())
    }

    fn draw_sprite(&mut self, x: usize, y: usize, n: usize) -> Result<()> {
        let x = self.registers[x] as usize % Self::SCREEN_WIDTH;
        let y = self.registers[y] as usize % Self::SCREEN_HEIGHT;

        self.registers[0xF] = 0;

        // sprite width is fixed to 8 pixels, height is n pixels
        for row in 0..n {
            let draw_y = (y + row) % Self::SCREEN_HEIGHT;
            let sprite_byte = self.ram[self.register_I as usize + row];
            for col in 0..8 {
                let draw_x = (x + col) % Self::SCREEN_WIDTH;
                let pixel_index = draw_y * Self::SCREEN_WIDTH + draw_x;
                let byte_index = pixel_index / 8;
                let bit_index = pixel_index % 8;

                let sprite_pixel_on = (sprite_byte >> (7 - col)) & 1 != 0;
                let screen_pixel_on = (self.gram[byte_index] >> (7 - bit_index)) & 1 != 0;

                if sprite_pixel_on {
                    if screen_pixel_on {
                        self.registers[0xF] = 1;
                    }
                    self.gram[byte_index] ^= 1 << (7 - bit_index);
                }
            }
        }

        Ok(())
    }
}
