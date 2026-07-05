use anyhow::Result;

pub struct Chip8Machine {
    pub ram: [u8; 4096],
    pub registers: [u8; 16],
    pub register_I: u16,
    pub pc: u16,
    pub sp: u16,
    pub gram: [u8; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
    pub keys: [bool; 16],
    pub remaining_dt: f64,
}

impl Chip8Machine {
    pub const SCREEN_WIDTH: usize = 64;
    pub const SCREEN_HEIGHT: usize = 32;
    pub const CYCLES_PER_SECOND: usize = 500;
    const STACK_START: usize = 0xEA0;

    pub fn new(rom_bytes: &[u8]) -> Result<Self> {
        let mut ram = [0; 4096];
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
            gram: [0; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
            keys: [false; 16],
            remaining_dt: 0.0,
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
            0x6000 => {
                // LD Vx, byte
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let byte = (opcode & 0x00FF) as u8;
                self.registers[x] = byte;
            },
            0xA000 => {
                // LD I, addr
                let addr = opcode & 0x0FFF;
                self.register_I = addr;
            },
            0xD000 => {
                // DRW Vx, Vy, nibble
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let n = (opcode & 0x000F) as usize;
                self.draw_sprite(x, y, n)?;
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
