use super::grid::paint_tip;
use crate::app::clay::{chip, one_line, paint_clay, CREAM};
use crate::app::theme::{self, bold, display};
use crate::app::App;
use eframe::egui::{self, vec2, Align, Color32, Layout, RichText, Sense, Stroke, Vec2};

impl App {
    /// Large preview and settings of the focused brush.
    pub(super) fn details(&self, ui: &mut egui::Ui) {
        let Some(brush_set) = &self.brush_set else {
            return;
        };
        let (Some(brush), Some(texture)) = (
            brush_set.brushes.get(self.focused),
            self.textures.get(self.focused),
        ) else {
            return;
        };

        let panel = ui.max_rect().shrink2(vec2(0.0, 3.0));
        paint_clay(ui.painter(), panel, 24.0, CREAM);
        ui.allocate_ui_at_rect(panel.shrink(16.0), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 7.0);
                let width = ui.available_width();
                let (well, _) = ui.allocate_exact_size(vec2(width, 132.0), Sense::hover());
                ui.painter().rect(
                    well,
                    16.0,
                    theme::COLOR_WELL,
                    Stroke::new(1.5_f32, Color32::from_rgb(0xE6, 0xD7, 0xBE)),
                );
                let preview = egui::Rect::from_center_size(well.center(), Vec2::splat(104.0));
                paint_tip(ui.painter(), texture, preview);
                ui.add_space(4.0);

                let title = one_line(
                    ui.painter(),
                    &brush.name,
                    display(18.0),
                    theme::COLOR_TITLE,
                    width,
                );
                ui.label(title).on_hover_text(&brush.name);

                let grain = if brush.grain.is_some() { "Yes" } else { "No" };
                for (name, value) in [
                    ("Diameter", format!("{:.0} px", brush.diameter_px)),
                    ("Angle", format!("{:.0}°", brush.angle_deg)),
                    ("Roundness", format!("{:.0}%", brush.roundness_pct)),
                    ("Spacing", format!("{:.0}%", brush.spacing_pct)),
                    ("Grain", grain.to_owned()),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).size(13.0).color(theme::COLOR_MUTED_TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(value).font(bold(13.0)));
                        });
                    });
                }

                ui.separator();
                ui.spacing_mut().interact_size.y = 28.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Pressure")
                            .size(12.5)
                            .color(theme::COLOR_MUTED_TEXT),
                    );
                    let mut any = false;
                    for (enabled, name, (fill, color)) in [
                        (brush.pressure_sensitive_size, "Size", theme::CHIP_BLUE),
                        (brush.pressure_sensitive_opacity, "Opacity", theme::CHIP_PURPLE),
                    ] {
                        if enabled {
                            any = true;
                            chip(ui, name, fill, color, width);
                        }
                    }
                    if !any {
                        ui.label(RichText::new("None").font(bold(12.5)));
                    }
                });
            });
        });
    }
}
