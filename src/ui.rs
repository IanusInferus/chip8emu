use crate::machine::Chip8Machine;
pub struct Ui {
    machine: Chip8Machine,
}

impl Ui {
    pub fn new(cc: &eframe::CreationContext, machine: Chip8Machine) -> Self {
        let _ = cc;
        Ui { machine }
    }
}

impl eframe::App for Ui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(127, 127, 127);
        ctx.set_visuals(visuals);
    
        let delta_time = ctx.input(|i| i.stable_dt);
        self.machine.run_frame(delta_time as f64);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Hello World!");

            let painter = ui.painter();

            let screenwidth = ctx.available_rect().width();
            let screenheight = ctx.available_rect().height();
            let normalized_screenwidth = screenwidth.min(screenheight);
            let scale = (((normalized_screenwidth - 2.0 * normalized_screenwidth * 0.1) / Chip8Machine::SCREEN_WIDTH as f32).floor() as usize).max(1);
            let padding = (normalized_screenwidth - scale as f32 * Chip8Machine::SCREEN_WIDTH as f32) * 0.5;
            let left_top = egui::pos2(
                ((screenwidth - normalized_screenwidth) / 2.0 + padding).floor(),
                ((screenheight - normalized_screenwidth) / 2.0 + padding).floor(),
            );
            
            for y in 0..Chip8Machine::SCREEN_HEIGHT {
                for x in 0..Chip8Machine::SCREEN_WIDTH {
                    let pixel_index = y * Chip8Machine::SCREEN_WIDTH + x;
                    let byte_index = pixel_index / 8;
                    let bit_index = pixel_index % 8;
                    let pixel_on = (self.machine.gram[byte_index] >> (7 - bit_index)) & 1 != 0;

                    let color = if pixel_on {
                        egui::Color32::from_rgb(223, 223, 0)
                    } else {
                        egui::Color32::from_rgb(0, 0, 223)
                    };
                    let rect = egui::Rect::from_min_size(
                        left_top + egui::vec2(x as f32 * scale as f32, y as f32 * scale as f32),
                        egui::vec2(scale as f32, scale as f32),
                    );
                    painter.rect_filled(rect, 0.0, color);
                }
            }
        });

        ctx.request_repaint();
    }
}
