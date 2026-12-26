use crate::app::clay::{chip, clay_button, dashed_outline, gradient_rect, paint_clay, CREAM, PINK};
use crate::app::theme::{self, bold, display};
use crate::app::{decor, App};
use eframe::egui::{self, vec2, Align, Color32, Layout, RichText, Sense, Stroke};

impl App {
    /// The "drop a file" surface shown while nothing is loaded.
    pub(super) fn drop_zone(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        paint_clay(ui.painter(), rect.shrink2(vec2(0.0, 3.0)), 28.0, CREAM);
        let dragging = ui.input(|i| !i.raw.hovered_files.is_empty());
        let border = if dragging {
            Stroke::new(3.0_f32, theme::COLOR_ACCENT)
        } else {
            Stroke::new(2.0_f32, theme::COLOR_SURFACE_BORDER)
        };
        dashed_outline(ui.painter(), rect.shrink(13.0), 18.0, border);
        let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
        decor::sparkle(ui.painter(), at(0.09, 0.17), 13.0, theme::COLOR_PETAL);
        decor::sparkle(ui.painter(), at(0.91, 0.24), 10.0, theme::COLOR_POLLEN);
        decor::sparkle(ui.painter(), at(0.86, 0.82), 12.0, theme::COLOR_CLOUD_LIP);

        const CONTENT_HEIGHT: f32 = 262.0;
        // Short windows drop the cloud so the format chips still fit.
        let compact = rect.height() < CONTENT_HEIGHT + 60.0;
        ui.allocate_ui_at_rect(rect.shrink(20.0), |ui| {
            ui.vertical_centered(|ui| {
                if compact {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.add_space(12.0);
                } else {
                    ui.add_space((ui.available_height() - CONTENT_HEIGHT) / 2.0);
                    let (cloud, _) = ui.allocate_exact_size(vec2(70.0, 60.0), Sense::hover());
                    decor::upload_cloud(ui.painter(), cloud.center());
                }
                ui.label(
                    RichText::new("Drop a brush file here")
                        .font(display(24.0))
                        .color(theme::COLOR_TITLE),
                );
                ui.colored_label(theme::COLOR_MUTED_TEXT, "or");
                let size = vec2(136.0, 44.0);
                if clay_button(ui, "Open file…", PINK, theme::COLOR_ON_PINK, size, 15.0).clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_file_dialog(&ctx);
                }
                ui.add_space(10.0);
                format_chips(ui);
            });
        });
    }

    pub(in crate::app) fn status_footer(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_footer")
            .exact_height(40.0)
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(20.0, 0.0)))
            .show(ctx, |ui| {
                paint_bar(ui);
                let flower = |ui: &mut egui::Ui, petal| {
                    let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    decor::flower(ui.painter(), rect.center(), 16.0, petal);
                };
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    flower(ui, Color32::WHITE);
                    ui.label(
                        RichText::new("Ready — no file loaded")
                            .font(bold(13.0))
                            .color(theme::COLOR_ON_BAR),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        flower(ui, Color32::from_rgb(0xB9, 0xA6, 0xE2));
                        flower(ui, theme::COLOR_PETAL);
                    });
                });
            });
    }
}

/// Paints the glossy orange background of the bottom bars.
pub(super) fn paint_bar(ui: &egui::Ui) {
    let bar = ui.max_rect().expand2(vec2(21.0, 1.0));
    ui.painter().add(gradient_rect(
        bar,
        0.0,
        theme::COLOR_BAR_TOP,
        theme::COLOR_BAR,
    ));
    ui.painter().hline(
        bar.x_range(),
        bar.top() + 1.5,
        Stroke::new(2.0_f32, theme::white(130)),
    );
}

/// The readable formats, centered, on as many rows as they need.
fn format_chips(ui: &mut egui::Ui) {
    let chips = [
        ("Procreate .brushset .brush", theme::CHIP_PINK),
        ("Photoshop .abr", theme::CHIP_BLUE),
        ("Krita .kpp .bundle", theme::CHIP_PURPLE),
        ("Clip Studio .sut", theme::CHIP_YELLOW),
    ];
    const GAP: f32 = 8.0;
    let width_of = |ui: &egui::Ui, text: &str| {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), bold(12.5), theme::COLOR_INK);
        galley.size().x + 24.0
    };

    let available = ui.available_width();
    let mut rows: Vec<(f32, Vec<_>)> = Vec::new();
    for (text, colors) in chips {
        let width = width_of(ui, text);
        match rows.last_mut() {
            Some((used, row)) if *used + GAP + width <= available => {
                *used += GAP + width;
                row.push((text, colors));
            }
            _ => rows.push((width, vec![(text, colors)])),
        }
    }
    for (width, row) in rows {
        ui.allocate_ui_with_layout(
            vec2(width, 28.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (text, (fill, color)) in row {
                    chip(ui, text, fill, color, f32::INFINITY);
                }
            },
        );
    }
}
