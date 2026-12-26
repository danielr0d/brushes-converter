use super::empty::paint_bar;
use crate::app::clay::{clay_button, disabled_button, focus_ring, paint_clay, Clay, BLUE, CREAM_BUTTON, PINK};
use crate::app::export::ExportFormat;
use crate::app::theme::{self, bold};
use crate::app::App;
use eframe::egui::{self, vec2, Align, Layout, RichText, Sense};

/// Below this window width the bar splits in two rows.
const ONE_ROW_MIN_WIDTH: f32 = 780.0;

impl App {
    pub(in crate::app) fn export_bar(&mut self, ctx: &egui::Context) {
        let one_row = ctx.screen_rect().width() >= ONE_ROW_MIN_WIDTH;
        egui::TopBottomPanel::bottom("export_bar")
            .exact_height(if one_row { 58.0 } else { 104.0 })
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(20.0, 0.0)))
            .show(ctx, |ui| {
                paint_bar(ui);
                ui.spacing_mut().item_spacing.x = 8.0;
                if one_row {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        self.selection_controls(ui);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.export_button(ui);
                            self.format_selector(ui);
                        });
                    });
                } else {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| self.selection_controls(ui));
                    ui.horizontal(|ui| {
                        self.format_selector(ui);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.export_button(ui);
                        });
                    });
                }
            });
    }

    fn selection_controls(&mut self, ui: &mut egui::Ui) {
        let button = |ui: &mut egui::Ui, text| {
            clay_button(ui, text, CREAM_BUTTON, theme::COLOR_INK, vec2(48.0, 32.0), 13.0)
        };
        if button(ui, "All").clicked() {
            self.selected.fill(true);
        }
        if button(ui, "None").clicked() {
            self.selected.fill(false);
        }
        let picked = format!("{} of {} picked", self.selected_count(), self.selected.len());
        ui.label(
            RichText::new(picked)
                .font(bold(13.0))
                .color(theme::COLOR_ON_BAR),
        );
    }

    /// Segmented control with one option per output format.
    fn format_selector(&mut self, ui: &mut egui::Ui) {
        const PAD: f32 = 4.0;
        let labels = ExportFormat::ALL.map(|format| {
            let galley = ui.painter().layout_no_wrap(
                format.label().to_owned(),
                bold(12.5),
                theme::COLOR_INK,
            );
            (format, galley)
        });
        let width: f32 = labels.iter().map(|(_, g)| g.size().x + 20.0).sum();
        let (track, _) = ui.allocate_exact_size(vec2(width + PAD * 2.0, 36.0), Sense::hover());
        paint_clay(ui.painter(), track, 14.0, Clay { gloss: 0, ..CREAM_BUTTON });

        let mut left = track.left() + PAD;
        for (format, galley) in labels {
            let rect = egui::Rect::from_min_size(
                egui::pos2(left, track.top() + PAD),
                vec2(galley.size().x + 20.0, track.height() - PAD * 2.0),
            );
            left = rect.right();
            let response = ui.interact(rect, ui.id().with(format.label()), Sense::click());
            if response.clicked() {
                self.export_format = format;
            }
            let active = self.export_format == format;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, active, format.label())
            });
            if active {
                paint_clay(ui.painter(), rect, 11.0, BLUE);
            } else if response.hovered() {
                ui.painter().rect_filled(rect, 11.0, theme::COLOR_WELL);
            }
            if response.has_focus() {
                focus_ring(ui.painter(), rect.shrink(1.0), 10.0);
            }
            ui.painter().galley(
                rect.center() - galley.size() / 2.0,
                galley,
                theme::COLOR_INK,
            );
        }
    }

    fn export_button(&mut self, ui: &mut egui::Ui) {
        let size = vec2(120.0, 36.0);
        let count = self.selected_count();
        if count == 0 {
            disabled_button(ui, "Pick some brushes", size, 13.5);
            return;
        }
        let label = match self.export_format.extension() {
            Some(ext) => format!("Export {count} ➡ .{ext}"),
            None => format!("Export {count} ➡ folder"),
        };
        if clay_button(ui, &label, PINK, theme::COLOR_ON_PINK, size, 13.5).clicked() {
            self.export_selected();
        }
    }
}
