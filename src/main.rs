use anyhow::{bail, Result};

mod buzzer;
mod machine;
mod ui;

use machine::Chip8Machine;
use ui::Ui;

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {:?}", err);
        usage();
        std::process::exit(1);
    }
}

fn usage() {
    eprintln!("Usage:");
    eprintln!("chip8emu <rom_path>");
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        bail!("Unknown syntax of arguments");
    }
    
    let rom_path = &args[1];
    let rom_bytes = std::fs::read(rom_path)?;
    let mut machine = Chip8Machine::new(&rom_bytes)?;
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0])
            .with_min_inner_size([640.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "CHIP-8 Emulator",
        options,
        Box::new(|cc| Ok(Box::new(Ui::new(cc, machine)))),
    );

    Ok(())
}
