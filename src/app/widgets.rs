use super::theme::COLOR_SURFACE;
use eframe::egui;

/// A flat surface frame for the header and export bar strips.
pub fn bar_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(COLOR_SURFACE)
        .inner_margin(egui::Margin::symmetric(16.0, 10.0))
}
