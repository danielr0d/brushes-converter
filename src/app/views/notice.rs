use crate::app::clay::{clay_button, dismiss_button, one_line, paint_clay, Clay, CREAM, GREEN};
use crate::app::theme::{self, bold};
use crate::app::{App, Notice};
use eframe::egui::{self, vec2, Align, Color32, Layout, Sense, Shape, Stroke};
use std::path::Path;

impl App {
    /// The outcome of the last action, if it hasn't been dismissed.
    pub(super) fn notice(&mut self, ui: &mut egui::Ui) {
        let Some(notice) = &self.notice else {
            return;
        };
        let (message, fill, lip, color) = match notice {
            Notice::Exported { count, path } => (
                format!(
                    "Saved {count} {} to {}",
                    if *count == 1 { "brush" } else { "brushes" },
                    path.display()
                ),
                theme::COLOR_SUCCESS_BG,
                Color32::from_rgb(0xB4, 0xD3, 0x9E),
                theme::COLOR_SUCCESS_TEXT,
            ),
            Notice::Error(message) => (
                message.clone(),
                theme::COLOR_ERROR_BG,
                Color32::from_rgb(0xE8, 0xB9, 0xB9),
                theme::COLOR_ERROR_TEXT,
            ),
        };
        let exported_to = match notice {
            Notice::Exported { path, .. } => Some(path.clone()),
            Notice::Error(_) => None,
        };

        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        let body = rect.shrink2(vec2(4.0, 2.0));
        let clay = Clay {
            top: Color32::WHITE,
            bottom: fill,
            lip,
            ..CREAM
        };
        paint_clay(ui.painter(), body, 16.0, clay);

        let mut dismissed = false;
        ui.allocate_ui_at_rect(body.shrink2(vec2(12.0, 0.0)), |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (icon, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                paint_icon(ui.painter(), icon, exported_to.is_some(), color);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    dismissed = dismiss_button(ui, color).clicked();
                    if let Some(path) = &exported_to {
                        let size = vec2(110.0, 30.0);
                        if clay_button(ui, "Show in folder", GREEN, theme::COLOR_SUCCESS_TEXT, size, 12.5)
                            .clicked()
                        {
                            show_in_folder(path);
                        }
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let width = ui.available_width();
                        let galley = one_line(ui.painter(), &message, bold(13.0), color, width);
                        ui.label(galley).on_hover_text(&message);
                    });
                });
            });
        });
        if dismissed {
            self.notice = None;
        }
    }
}

fn paint_icon(painter: &egui::Painter, rect: egui::Rect, success: bool, color: Color32) {
    let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
    let stroke = Stroke::new(2.4_f32, color);
    if success {
        let check = vec![at(0.17, 0.52), at(0.4, 0.75), at(0.85, 0.27)];
        painter.add(Shape::line(check, stroke));
    } else {
        painter.circle_stroke(rect.center(), 8.0, stroke);
        painter.line_segment([at(0.5, 0.3), at(0.5, 0.54)], stroke);
        painter.circle_filled(at(0.5, 0.69), 1.4, color);
    }
}

/// Shows the exported file or folder selected in the system's file manager,
/// or just opens the folder holding it if there is no way to select it.
fn show_in_folder(path: &Path) {
    if opener::reveal(path).is_ok() {
        return;
    }
    if let Some(folder) = path.parent() {
        // Failing to launch a file manager doesn't affect the export itself.
        let _ = opener::open(folder);
    }
}
