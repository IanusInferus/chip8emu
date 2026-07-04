use anyhow::Result;

pub struct Chip8Machine {
    pub ram: [u8; 4096],
    pub registers: [u8; 16],
    pub pc: u16,
    pub sp: u16,
}

impl Chip8Machine {
    pub fn new(rom_bytes: &[u8]) -> Result<Self> {
        Ok(Chip8Machine {
            ram: [0; 4096],
            registers: [0; 16],
            pc: 0x200,
            sp: 0,
        })
    }
    pub fn run_frame(&mut self, _dt: f64) {

    }
}
