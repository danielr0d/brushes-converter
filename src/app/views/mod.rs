mod details;
mod empty;
mod export_bar;
mod grid;
mod header;
mod notice;

use super::{decor, App};
use eframe::egui::{self, vec2, Rect};

const DETAILS_WIDTH: f32 = 232.0;
const DETAILS_GAP: f32 = 16.0;
/// Below this content width the details panel is hidden to leave room for
/// the grid.
const DETAILS_MIN_CONTENT_WIDTH: f32 = 640.0;

impl App {
    pub(super) fn content(&mut self, ctx: &egui::Context) {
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
                    self.notice(ui);
                    if self.brush_set.is_some() {
                        self.grid(ui);
                    } else {
                        self.drop_zone(ui);
                    }
                });
            });
    }
}
