use crate::core::APP_NAME;
use eframe::egui;

pub struct HelloApp;

impl Default for HelloApp {
    fn default() -> Self {
        Self
    }
}

impl eframe::App for HelloApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Top menu bar: spans the full width of the interface.
        egui::Panel::top("menu_bar").show(ui, |ui| {
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    if ui
                        .add(egui::Button::new((
                            egui::Image::new(egui::include_image!("icons/plus.svg"))
                                .fit_to_original_size(0.6)
                                .tint(egui::Color32::WHITE),
                            egui::RichText::new("Add Database").size(14.0),
                        )))
                        .clicked()
                    {
                        // Action to add a database (to be implemented)
                    }
                });
                ui.add_space(8.0);
            });
        });

        // Left sidebar (version label only)
        egui::Panel::left("sidebar")
            .default_size(200.0)
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    ui.label(format!("{} v0.1.0", APP_NAME));
                });
            });

        // Main content: centered horizontally and vertically in the area
        // outside the sidebar and top menu bar.
        ui.vertical_centered(|ui| {
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(APP_NAME)
                                .color(egui::Color32::GRAY)
                                .size(48.0)
                                .strong(),
                        )
                        .selectable(false),
                    );
                },
            );
        });
    }
}

pub fn run() -> eframe::Result {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|cc| {
            egui_extras::loaders::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(HelloApp))
        }),
    )
}
