use crate::machine::Chip8Machine;
pub struct Ui {
    machine: Chip8Machine,
    physical_keys: [bool; 16],
    ui_keys: [bool; 16],
}

impl Ui {
    pub fn new(cc: &eframe::CreationContext, machine: Chip8Machine) -> Self {
        let _ = cc;
        Ui { machine, physical_keys: [false; 16], ui_keys: [false; 16] }
    }
}

impl eframe::App for Ui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = egui::Color32::from_rgb(127, 127, 127);
        visuals.selection.bg_fill = visuals.widgets.active.bg_fill;
        visuals.selection.stroke = visuals.widgets.active.bg_stroke;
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

            let key_map = [
                ("1", 0x1), ("2", 0x2), ("3", 0x3), ("C", 0xC),
                ("4", 0x4), ("5", 0x5), ("6", 0x6), ("D", 0xD),
                ("7", 0x7), ("8", 0x8), ("9", 0x9), ("E", 0xE),
                ("A", 0xA), ("0", 0x0), ("B", 0xB), ("F", 0xF),
            ];

            let key_scale =  scale * 6;
            let key_padding =  scale;
            let key_size = key_scale + key_padding;
            let key_left_top = left_top + egui::vec2((scale as f32 * Chip8Machine::SCREEN_WIDTH as f32 - 4.0 * key_size as f32) * 0.5, scale as f32 * Chip8Machine::SCREEN_HEIGHT as f32 + padding);

            for (i, &(key_label, key_code)) in key_map.iter().enumerate() {
                let fixed_rect = egui::Rect::from_min_size(
                    key_left_top + egui::vec2((key_size * (i % 4)) as f32, (key_size * (i / 4)) as f32), 
                    egui::vec2(key_size as f32, key_size as f32)
                );

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(fixed_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        let mut btn = egui::Button::new(key_label.to_string()).min_size(egui::vec2(key_scale as f32, key_scale as f32));
                        if self.physical_keys[key_code] {
                            btn = btn.selected(true);
                        }
                        if ui.add(btn).clicked() {
                            self.ui_keys[key_code] = true;
                        } else {
                            self.ui_keys[key_code] = false;
                        }
                        self.machine.keys[key_code] = self.physical_keys[key_code] || self.ui_keys[key_code];
                    });
                });
            }
        });

        ctx.input(|i| {
            self.physical_keys[0x0] = i.key_down(egui::Key::X);
            self.physical_keys[0x1] = i.key_down(egui::Key::Num1);
            self.physical_keys[0x2] = i.key_down(egui::Key::Num2);
            self.physical_keys[0x3] = i.key_down(egui::Key::Num3);
            self.physical_keys[0x4] = i.key_down(egui::Key::Q);
            self.physical_keys[0x5] = i.key_down(egui::Key::W);
            self.physical_keys[0x6] = i.key_down(egui::Key::E);
            self.physical_keys[0x7] = i.key_down(egui::Key::A);
            self.physical_keys[0x8] = i.key_down(egui::Key::S);
            self.physical_keys[0x9] = i.key_down(egui::Key::D);
            self.physical_keys[0xA] = i.key_down(egui::Key::Z);
            self.physical_keys[0xB] = i.key_down(egui::Key::C);
            self.physical_keys[0xC] = i.key_down(egui::Key::Num4);
            self.physical_keys[0xD] = i.key_down(egui::Key::R);
            self.physical_keys[0xE] = i.key_down(egui::Key::F);
            self.physical_keys[0xF] = i.key_down(egui::Key::V);
            for i in 0..16 {
                self.machine.keys[i] = self.physical_keys[i] || self.ui_keys[i];
            }
        });

        ctx.request_repaint();
    }
}
