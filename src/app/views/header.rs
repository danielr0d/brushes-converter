use crate::app::clay::{chip, clay_button, gradient_rect, PINK};
use crate::app::theme::{self, display};
use crate::app::{decor, App};
use eframe::egui::{self, vec2, Align, Color32, Layout, RichText, Sense};

impl App {
    pub(in crate::app) fn header(&mut self, ctx: &egui::Context) {
        let panel = egui::TopBottomPanel::top("header")
            .exact_height(60.0)
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(20.0, 0.0)))
            .show(ctx, |ui| {
                let bar = ui.max_rect().expand2(vec2(20.0, 0.0));
                ui.painter().add(gradient_rect(
                    bar.expand(1.0),
                    0.0,
                    Color32::from_rgb(0xF2, 0xFB, 0xFF),
                    theme::COLOR_HEADER,
                ));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let (logo, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                    decor::flower(ui.painter(), logo.center(), 28.0, theme::COLOR_PETAL);
                    ui.label(
                        RichText::new("Brush Converter")
                            .font(display(23.0))
                            .color(theme::COLOR_TITLE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let size = vec2(112.0, 36.0);
                        if clay_button(ui, "Open file…", PINK, theme::COLOR_ON_PINK, size, 14.0)
                            .clicked()
                        {
                            self.open_file_dialog(ctx);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            self.source_chips(ui);
                        });
                    });
                });
            });
        decor::scallops(ctx, panel.response.rect, theme::COLOR_HEADER);
    }

    /// File name and "app · brush count" of the loaded file.
    fn source_chips(&self, ui: &mut egui::Ui) {
        let (Some(source), Some(brush_set)) = (&self.source, &self.brush_set) else {
            return;
        };
        const COUNT_WIDTH: f32 = 140.0;
        let name_width = ui.available_width() - COUNT_WIDTH - ui.spacing().item_spacing.x;
        if name_width >= 80.0 {
            let (fill, text) = (theme::COLOR_SURFACE, theme::COLOR_INK);
            chip(ui, &source.file_name, fill, text, name_width).on_hover_text(&source.file_name);
        }
        let count = brush_set.brushes.len();
        let label = match source.format {
            Some(format) => format!("{} · {count}", format.app_name()),
            None => count.to_string(),
        };
        let (fill, text) = theme::CHIP_PINK;
        chip(ui, &label, fill, text, COUNT_WIDTH);
    }
}
