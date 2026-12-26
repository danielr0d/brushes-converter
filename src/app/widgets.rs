use super::theme::{COLOR_SURFACE, COLOR_SURFACE_BORDER};
use eframe::egui;

/// A card-style frame for brush thumbnails: surface fill, subtle border and shadow.
pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(COLOR_SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, COLOR_SURFACE_BORDER))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(10.0))
        .shadow(egui::epaint::Shadow {
            offset: egui::vec2(0.0, 1.0),
            blur: 6.0,
            spread: 0.0,
            color: egui::Color32::from_black_alpha(60),
        })
}

/// A flat surface frame for the header and export bar strips.
pub fn bar_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(COLOR_SURFACE)
        .inner_margin(egui::Margin::symmetric(16.0, 10.0))
}
