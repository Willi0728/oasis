//! This file contains the contents of the app interface.
//! It is displayed by the [crate] module in [fn@crate::main].

use eframe::CreationContext;
use egui::{CentralPanel, Context};
use egui_extras::{Column, TableBuilder};
use std::time::Duration;

/// The app data
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub(crate) struct App {
    fov: u64,
    paused: bool,
}

impl Default for App {
    /// Generate default settings values for the first time a player joins
    fn default() -> Self {
        Self {
            fov: 70,
            paused: false,
        }
    }
}

impl App {
    /// This function is called on load. It loads the value from storage,
    /// otherwise it uses the default value.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Self::default()
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Handles pinch and zoom gestures on multitouch devices.
        // FIXME Other input devices will not work when zoomed in
        ctx.input(|i| {
            // Retrieve the zoom gestures during this frame
            let zoom_delta = i.zoom_delta();
            if zoom_delta != 1.0 {
                let new_zoom = (ctx.zoom_factor() * zoom_delta).clamp(0.5, 2.0);
                ctx.set_zoom_factor(new_zoom);
            }
        });
        // The main panel; the center part of the screen
        CentralPanel::default().show(ctx, |ui| {
            // FIXME my attempt at making a horizontally grouped, horizontally centered container
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                // Field-of-view dragger
                ui.label("FOV: ");
                ui.add(egui::DragValue::new(&mut self.fov).speed(0.01));
            });
        });
        let new_viewport_id = egui::ViewportId::from_hash_of("settings");
        ctx.show_viewport_deferred(
            new_viewport_id,
            egui::ViewportBuilder::default(),
            move |ctx, _ui| {
                CentralPanel::default().show(ctx, |ui| {
                    let mut fov = 0;
                    TableBuilder::new(ui)
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .header(20.0, |mut header| {
                            header.col(|ui| {
                                ui.heading("Setting");
                            });
                            header.col(|ui| {
                                ui.heading("Value");
                            });
                            header.col(|ui| {
                                ui.heading("Description");
                            });
                        })
                        .body(|mut body| {
                            body.row(20.0, |mut row| {
                                row.col(|ui| {
                                    ui.label("FOV");
                                });
                                row.col(|ui| {
                                    ui.add(egui::DragValue::new(&mut fov).speed(0.01));
                                });
                                row.col(|ui| {
                                    ui.label("Field of view");
                                });
                            });
                        });
                });
            },
        );
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / 60.0))
    }
    /// Save settings to disk or cache
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        // Save places:
        //  - macOS: /Library/Application Support/Project/app.ron
        //  - Windows: %APPDATA%\Project\data\app.ron
        //  - Linux: ~/.local/share/Project/app.ron
        //  - Web: localStorage
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}
