use anyhow::Result;

pub struct Chip8Machine {
    pub ram: [u8; 4096],
    pub registers: [u8; 16],
    pub pc: u16,
    pub sp: u16,
    pub gram: [u8; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
    pub keys: [bool; 16],
    pub remaining_dt: f64,
    pub scan_index: usize,
}

impl Chip8Machine {
    pub const SCREEN_WIDTH: usize = 64;
    pub const SCREEN_HEIGHT: usize = 32;
    pub const CYCLES_PER_SECOND: usize = 500;

    pub fn new(rom_bytes: &[u8]) -> Result<Self> {
        Ok(Chip8Machine {
            ram: [0; 4096],
            registers: [0; 16],
            pc: 0x200,
            sp: 0,
            gram: [0; Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT / 8],
            keys: [false; 16],
            remaining_dt: 0.0,
            scan_index: 0,
        })
    }
    pub fn run_frame(&mut self, dt: f64) {
        self.remaining_dt += dt;

        let remaining_cycles = (self.remaining_dt * Self::CYCLES_PER_SECOND as f64).floor() as usize;
        self.remaining_dt -= remaining_cycles as f64 / Self::CYCLES_PER_SECOND as f64;

        for _ in 0..remaining_cycles {
            self.run_cycle();
        }
    }

    fn run_cycle(&mut self) {
        let x = self.scan_index % Self::SCREEN_WIDTH;
        let y = self.scan_index / Self::SCREEN_WIDTH;
        let pixel_index = y * Chip8Machine::SCREEN_WIDTH + x;
        let byte_index = pixel_index / 8;
        let bit_index = pixel_index % 8;

        self.gram[byte_index] ^= 1 << (7 - bit_index);

        self.scan_index = (self.scan_index + 1) % (Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT);
    }
}
