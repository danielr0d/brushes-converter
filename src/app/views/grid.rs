use crate::app::clay::{
    clay_checkbox, dashed_outline, focus_ring, one_line, paint_clay, Clay, CREAM,
};
use crate::app::theme::{self, bold};
use crate::app::App;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, Layout, Painter, Rect, Sense, Stroke, TextureHandle, Vec2,
};

const CARD_MIN_WIDTH: f32 = 104.0;
const CARD_HEIGHT: f32 = 124.0;
const CARD_GAP: f32 = 10.0;
const CARD_RADIUS: f32 = 18.0;
/// Room around the cards for their lip and shadow.
const EDGE: f32 = 6.0;

impl App {
    /// Every loaded brush as a card: checkbox, size, tip and name.
    pub(super) fn grid(&mut self, ui: &mut egui::Ui) {
        let Some(brush_set) = &self.brush_set else {
            return;
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(CARD_GAP);
                let width = ui.available_width() - 2.0 * EDGE;
                let columns = (((width + CARD_GAP) / (CARD_MIN_WIDTH + CARD_GAP)) as usize).max(1);
                let card_width =
                    (width - CARD_GAP * (columns as f32 - 1.0)) / columns as f32;
                let count = brush_set.brushes.len();
                let rows = count.div_ceil(columns);
                let height = rows as f32 * (CARD_HEIGHT + CARD_GAP) + EDGE;
                let (area, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());

                for (i, brush) in brush_set.brushes.iter().enumerate() {
                    let cell = vec2((i % columns) as f32, (i / columns) as f32);
                    let step = vec2(card_width + CARD_GAP, CARD_HEIGHT + CARD_GAP);
                    let rect = Rect::from_min_size(
                        area.min + vec2(EDGE, 2.0) + cell * step,
                        vec2(card_width, CARD_HEIGHT),
                    );
                    if !ui.is_rect_visible(rect.expand(EDGE)) {
                        continue;
                    }
                    let id = ui.id().with(("brush", i));
                    let response = ui
                        .interact(rect, id, Sense::click())
                        .on_hover_text(&brush.name);
                    response.widget_info(|| {
                        let label = format!("Show details for {}", brush.name);
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, label)
                    });
                    if response.clicked() {
                        self.focused = i;
                    }
                    let focused = self.focused == i;

                    let mut card = ui.child_ui(rect, Layout::default());
                    if !self.selected[i] {
                        card.set_opacity(0.55);
                    }
                    paint_card(card.painter(), rect, focused);
                    if response.has_focus() {
                        focus_ring(card.painter(), rect, CARD_RADIUS);
                    }

                    let inner = rect.shrink(12.0);
                    card.painter().text(
                        inner.right_top() + vec2(0.0, 8.5),
                        Align2::RIGHT_CENTER,
                        format!("{:.0} px", brush.diameter_px),
                        bold(11.5),
                        theme::COLOR_MUTED_TEXT,
                    );
                    let tip = Rect::from_center_size(
                        pos2(rect.center().x, inner.top() + 50.0),
                        Vec2::splat(54.0),
                    );
                    paint_tip(card.painter(), &self.textures[i], tip);
                    let name = one_line(
                        card.painter(),
                        &brush.name,
                        bold(12.5),
                        theme::COLOR_INK,
                        inner.width(),
                    );
                    card.painter().galley(
                        pos2(
                            rect.center().x - name.size().x / 2.0,
                            inner.bottom() - name.size().y,
                        ),
                        name,
                        theme::COLOR_INK,
                    );

                    let checkbox = Rect::from_min_size(inner.min, Vec2::splat(18.0));
                    let label = format!("Include {}", brush.name);
                    clay_checkbox(
                        &card,
                        checkbox,
                        id.with("include"),
                        &mut self.selected[i],
                        &label,
                    );
                }
            });
    }
}

fn paint_card(painter: &Painter, rect: Rect, focused: bool) {
    let lip = if focused {
        Color32::from_rgb(0x8F, 0xC2, 0xE3)
    } else {
        CREAM.lip
    };
    paint_clay(painter, rect, CARD_RADIUS, Clay { lip, ..CREAM });
    if focused {
        let stroke = Stroke::new(2.0_f32, theme::COLOR_ACCENT);
        dashed_outline(painter, rect.shrink(5.0), CARD_RADIUS - 5.0, stroke);
    }
}

/// Paints a tip preview as large as fits in `bounds`, keeping its proportions.
pub(super) fn paint_tip(painter: &Painter, texture: &TextureHandle, bounds: Rect) {
    let size = texture.size_vec2();
    let scale = (bounds.width() / size.x).min(bounds.height() / size.y);
    painter.image(
        texture.id(),
        Rect::from_center_size(bounds.center(), size * scale),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}
