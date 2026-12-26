use super::clay::{clay_button, PINK};
use super::export::ExportFormat;
use super::theme::{
    COLOR_ACCENT, COLOR_BG, COLOR_ERROR_BG, COLOR_MUTED_TEXT, COLOR_ON_PINK, COLOR_SURFACE,
    COLOR_SURFACE_BORDER,
};
use super::widgets::{bar_frame, card_frame};
use super::App;
use eframe::egui;

impl App {
    pub(super) fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .exact_height(56.0)
            .frame(bar_frame())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Brush Converter");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if open_button(ui).clicked() {
                            self.open_file_dialog(ctx);
                        }
                    });
                });
            });
    }

    pub(super) fn export_bar(&mut self, ctx: &egui::Context) {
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

    pub(super) fn content(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(COLOR_BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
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

                ui.add_space(12.0);

                if let Some(brush_set) = &self.brush_set {
                    let textures = &self.textures;
                    let selected = &mut self.selected;
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for (i, (brush, texture)) in
                                    brush_set.brushes.iter().zip(textures).enumerate()
                                {
                                    card_frame().show(ui, |ui| {
                                        ui.set_width(100.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.checkbox(&mut selected[i], "");
                                            });
                                            ui.add(
                                                egui::Image::new(texture)
                                                    .fit_to_exact_size(egui::vec2(72.0, 72.0)),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(&brush.name);
                                        });
                                    });
                                }
                            });
                        });
                } else {
                    let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());
                    let border_color = if dragging {
                        COLOR_ACCENT
                    } else {
                        COLOR_SURFACE_BORDER
                    };
                    egui::Frame::none()
                        .fill(COLOR_SURFACE)
                        .stroke(egui::Stroke::new(1.5_f32, border_color))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::same(32.0))
                        .show(ui, |ui| {
                            ui.set_min_height(220.0);
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.colored_label(COLOR_MUTED_TEXT, "Drop a brush file here");
                                ui.add_space(4.0);
                                ui.colored_label(COLOR_MUTED_TEXT, "or");
                                ui.add_space(8.0);
                                if open_button(ui).clicked() {
                                    self.open_file_dialog(ctx);
                                }
                            });
                        });
                }
            });
    }
}

fn open_button(ui: &mut egui::Ui) -> egui::Response {
    let size = egui::vec2(112.0, 36.0);
    clay_button(ui, "Open file…", PINK, COLOR_ON_PINK, size, 14.0)
}
