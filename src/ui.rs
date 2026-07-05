use crate::machine::Chip8Machine;
pub struct Ui {
    machine: Chip8Machine,
    physical_keys: [bool; 16],
    ui_keys: [bool; 16],
    physical_key_timers: [f32; 16],
    ui_key_timers: [f32; 16],
}

impl Ui {
    const KEY_LATCH_TIME: f32 = 0.03;

    pub fn new(cc: &eframe::CreationContext, machine: Chip8Machine) -> Self {
        let _ = cc;
        Ui { machine, physical_keys: [false; 16], ui_keys: [false; 16], physical_key_timers: [0.0; 16], ui_key_timers: [0.0; 16] }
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
        self.machine.run_frame(delta_time as f64).unwrap();

        egui::CentralPanel::default().show(ctx, |ui| {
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
                (0x1, "1"), (0x2, "2"), (0x3, "3"), (0xC, "C"),
                (0x4, "4"), (0x5, "5"), (0x6, "6"), (0xD, "D"),
                (0x7, "7"), (0x8, "8"), (0x9, "9"), (0xE, "E"),
                (0xA, "A"), (0x0, "0"), (0xB, "B"), (0xF, "F"),
            ];

            let key_scale =  scale * 6;
            let key_padding =  scale;
            let key_size = key_scale + key_padding;
            let key_left_top = left_top + egui::vec2((scale as f32 * Chip8Machine::SCREEN_WIDTH as f32 - 4.0 * key_size as f32) * 0.5, scale as f32 * Chip8Machine::SCREEN_HEIGHT as f32 + padding);

            for (i, &(key_code, key_label)) in key_map.iter().enumerate() {
                let fixed_rect = egui::Rect::from_min_size(
                    key_left_top + egui::vec2((key_size * (i % 4)) as f32, (key_size * (i / 4)) as f32), 
                    egui::vec2(key_size as f32, key_size as f32)
                );

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(fixed_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        let mut btn: egui::Button<'_> = egui::Button::new(key_label.to_string()).min_size(egui::vec2(key_scale as f32, key_scale as f32));
                        btn = btn.sense(egui::Sense::click_and_drag());
                        if self.physical_keys[key_code] {
                            btn = btn.selected(true);
                            ui.add(btn);
                        } else {
                            let response = ui.add(btn);
                            if response.is_pointer_button_down_on() {
                                if !self.ui_keys[key_code] {
                                    if self.machine.need_new_key_in_Vx.is_some() {
                                        self.machine.new_key_pressed = true;
                                        self.machine.new_key_released = false;
                                    }
                                }
                                self.ui_keys[key_code] = true;
                                self.ui_key_timers[key_code] = Self::KEY_LATCH_TIME;
                                self.machine.keys[key_code] = self.physical_keys[key_code] || self.ui_keys[key_code];
                            } else if self.ui_key_timers[key_code] > 0.0 {
                                self.ui_key_timers[key_code] = (self.ui_key_timers[key_code] - delta_time).max(0.0);
                            } else {
                                if self.ui_keys[key_code] {
                                    if self.machine.new_key_pressed {
                                        self.machine.new_key_released = true;
                                        return;
                                    }
                                }
                                self.ui_keys[key_code] = false;
                                self.machine.keys[key_code] = self.physical_keys[key_code] || self.ui_keys[key_code];
                            }
                        }
                    });
                });
            }
        });

        ctx.input(|i| {
            let key_map:[(usize, egui::Key); 16] = [
                (0x0, egui::Key::X), (0x1, egui::Key::Num1), (0x2, egui::Key::Num2), (0x3, egui::Key::Num3),
                (0x4, egui::Key::Q), (0x5, egui::Key::W), (0x6, egui::Key::E), (0x7, egui::Key::A),
                (0x8, egui::Key::S), (0x9, egui::Key::D), (0xA, egui::Key::Z), (0xB, egui::Key::C),
                (0xC, egui::Key::Num4), (0xD, egui::Key::R), (0xE, egui::Key::F), (0xF, egui::Key::V),
            ];

            for &(key_code, key) in key_map.iter() {
                if i.key_down(key) {
                    if !self.physical_keys[key_code] {
                        if self.machine.need_new_key_in_Vx.is_some() {
                            self.machine.new_key_pressed = true;
                            self.machine.new_key_released = false;
                        }
                    }
                    self.physical_keys[key_code] = true;
                    self.physical_key_timers[key_code] = Self::KEY_LATCH_TIME;
                    self.machine.keys[key_code] = self.physical_keys[key_code] || self.ui_keys[key_code];
                } else if self.physical_key_timers[key_code] > 0.0 {
                    self.physical_key_timers[key_code] = (self.physical_key_timers[key_code] - delta_time).max(0.0);
                } else {
                    if self.physical_keys[key_code] {
                        if self.machine.new_key_pressed {
                            self.machine.new_key_released = true;
                            return;
                        }
                    }
                    self.physical_keys[key_code] = false;
                    self.machine.keys[key_code] = self.physical_keys[key_code] || self.ui_keys[key_code];
                }
            }
        });

        ctx.request_repaint();
    }
}
