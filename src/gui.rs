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
        // Sidebar a la izquierda
        egui::Panel::left("sidebar")
            .default_size(200.0)
            .show(ui, |ui| {
                ui.heading("Menú");
                ui.separator();
                if ui.button("Inicio").clicked() {
                    // Acción de navegación (por implementar)
                }
                if ui.button("Bases de datos").clicked() {
                    // Acción de navegación (por implementar)
                }
                if ui.button("Consultas").clicked() {
                    // Acción de navegación (por implementar)
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    ui.label(format!("{} v0.1.0", APP_NAME));
                });
            });

        // Contenido principal: centrado horizontal y verticalmente en el área
        // que no pertenece al sidebar.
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
        Box::new(|_cc| Ok(Box::new(HelloApp))),
    )
}
