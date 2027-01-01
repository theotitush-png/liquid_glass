use crate::{hotkey::Hotkey, settings::Settings};
use eframe::egui;
use global_hotkey::GlobalHotKeyEvent;
use std::sync::mpsc::TryRecvError;

pub struct CompanionApp {
    settings: Settings,
    _hotkey: Option<Hotkey>,
    hotkey_error: Option<String>,
    visible: bool,
    status: String,
}

impl CompanionApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.window_rounding = egui::CornerRadius::same(22);
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgba_unmultiplied(25, 30, 43, 220);
        cc.egui_ctx.set_style(style);

        let (hotkey, hotkey_error) = match Hotkey::register_toggle() {
            Ok(h) => (Some(h), None),
            Err(e) => (None, Some(format!("Global K hotkey unavailable: {e}"))),
        };

        Self {
            settings: Settings::load(),
            _hotkey: hotkey,
            hotkey_error,
            visible: true,
            status: "Standalone companion • not connected to the game".into(),
        }
    }

    fn accent(&self) -> egui::Color32 {
        let [r, g, b] = self.settings.accent;
        egui::Color32::from_rgb(
            (r.clamp(0.0, 1.0) * 255.0) as u8,
            (g.clamp(0.0, 1.0) * 255.0) as u8,
            (b.clamp(0.0, 1.0) * 255.0) as u8,
        )
    }

    fn glass_frame(&self) -> egui::Frame {
        let alpha = (self.settings.glass_opacity.clamp(0.2, 1.0) * 235.0) as u8;
        egui::Frame::window(&egui::Style::default())
            .fill(egui::Color32::from_rgba_unmultiplied(22, 27, 40, alpha))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_white_alpha(32)))
            .corner_radius(egui::CornerRadius::same(20))
            .inner_margin(egui::Margin::same(18))
    }
}

impl eframe::App for CompanionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match GlobalHotKeyEvent::receiver().try_recv() {
            Ok(event) => {
                if event.state == global_hotkey::HotKeyState::Pressed {
                    self.visible = !self.visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                }
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {}
        }

        if !self.visible {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(12, 15, 24)))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                egui::Frame::NONE.show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("ROB RUN").size(12.0).strong().color(self.accent()));
                        ui.heading(egui::RichText::new("Liquid Glass").size(27.0).strong());
                        ui.label(egui::RichText::new("COMPANION PANEL").size(10.0).color(egui::Color32::GRAY));
                    });
                });
                ui.add_space(18.0);

                self.glass_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Appearance").size(17.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("● LIVE UI").size(10.0).color(self.accent()));
                        });
                    });
                    ui.add_space(12.0);

                    ui.label("Accent color");
                    let mut color = self.accent();
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        self.settings.accent = [
                            color.r() as f32 / 255.0,
                            color.g() as f32 / 255.0,
                            color.b() as f32 / 255.0,
                        ];
                        self.settings.save();
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Glass opacity");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!("{:.0}%", self.settings.glass_opacity * 100.0));
                        });
                    });
                    if ui.add(egui::Slider::new(&mut self.settings.glass_opacity, 0.35..=1.0).show_value(false)).changed() {
                        self.settings.save();
                    }

                    ui.add_space(8.0);
                    if ui.checkbox(&mut self.settings.show_clock, "Show clock in panel").changed() {
                        self.settings.save();
                    }
                    if ui.checkbox(&mut self.settings.compact_mode, "Compact layout").changed() {
                        self.settings.save();
                    }
                });

                ui.add_space(12.0);
                self.glass_frame().show(ui, |ui| {
                    ui.label(egui::RichText::new("Companion status").size(16.0).strong());
                    ui.add_space(6.0);
                    ui.label(&self.status);
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("This app does not read game memory, inject into ROB RUN, or display player ESP.").size(11.0).color(egui::Color32::GRAY));
                });

                if let Some(error) = &self.hotkey_error {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(error).size(11.0).color(egui::Color32::YELLOW));
                } else {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Press K to show or hide this window").size(11.0).color(egui::Color32::GRAY));
                }
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}
