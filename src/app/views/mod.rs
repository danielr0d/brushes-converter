mod details;
mod empty;
mod grid;
mod header;

use crate::app::export::ExportFormat;
use crate::app::theme::{COLOR_ERROR_BG, COLOR_MUTED_TEXT, COLOR_SURFACE};
use crate::app::widgets::bar_frame;
use crate::app::{decor, App};
use eframe::egui::{self, vec2, Rect};

const DETAILS_WIDTH: f32 = 232.0;
const DETAILS_GAP: f32 = 16.0;
/// Below this content width the details panel is hidden to leave room for
/// the grid.
const DETAILS_MIN_CONTENT_WIDTH: f32 = 640.0;

impl App {
    pub(in crate::app) fn export_bar(&mut self, ctx: &egui::Context) {
        if let Some(brush_set) = &self.brush_set {
            let total = brush_set.brushes.len();
            let selected_count = self.selected_count();
            egui::TopBottomPanel::bottom("export_bar")
                .frame(bar_frame())
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Select all").clicked() {
                            self.selected.iter_mut().for_each(|s| *s = true);
                        }
                        if ui.button("Select none").clicked() {
                            self.selected.iter_mut().for_each(|s| *s = false);
                        }
                        ui.colored_label(
                            COLOR_MUTED_TEXT,
                            format!("{selected_count} of {total} selected"),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Export…").clicked() {
                                self.export_selected();
                            }
                            egui::ComboBox::new("export_format", "")
                                .selected_text(self.export_format.label())
                                .show_ui(ui, |ui| {
                                    for format in ExportFormat::ALL {
                                        ui.selectable_value(
                                            &mut self.export_format,
                                            format,
                                            format.label(),
                                        );
                                    }
                                });
                            ui.label("Convert into:");
                        });
                    });
                });
        }
    }

    pub(in crate::app) fn content(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let full = ui.max_rect();
                decor::sky(ui.painter(), full);

                let area = Rect::from_min_max(
                    full.min + vec2(20.0, 28.0),
                    full.max - vec2(20.0, 14.0),
                );
                let mut main = area;
                if self.brush_set.is_some() && area.width() >= DETAILS_MIN_CONTENT_WIDTH {
                    let split = area.right() - DETAILS_WIDTH;
                    main.set_right(split - DETAILS_GAP);
                    let side = area.with_min_x(split);
                    ui.allocate_ui_at_rect(side, |ui| self.details(ui));
                }
                ui.allocate_ui_at_rect(main, |ui| {
                    self.status(ui);
                    if self.brush_set.is_some() {
                        self.grid(ui);
                    } else {
                        self.drop_zone(ui);
                    }
                });
            });
    }

    fn status(&self, ui: &mut egui::Ui) {
        if let Some(err) = &self.error {
            egui::Frame::none()
                .fill(COLOR_ERROR_BG)
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.colored_label(ui.visuals().error_fg_color, err);
                });
        } else {
            egui::Frame::none()
                .fill(COLOR_SURFACE)
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.colored_label(COLOR_MUTED_TEXT, &self.status);
                });
        }
    }
}
