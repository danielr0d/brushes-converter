//! Clay-meets-Y2K surfaces: puffy gradient bodies with a glossy highlight, a
//! solid lip underneath and a soft shadow. egui has no inset shadows or
//! gradients, so the bodies are vertex-colored meshes.

use super::theme::{self, bold};
use eframe::egui::{
    self, epaint, pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    Ui, Vec2,
};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

/// Colors of a clay surface.
#[derive(Clone, Copy)]
pub struct Clay {
    pub top: Color32,
    pub bottom: Color32,
    /// The solid edge visible below the body.
    pub lip: Color32,
    pub lip_height: f32,
    /// Opacity of the glossy highlight, 0-255.
    pub gloss: u8,
    pub shadow: bool,
}

pub const PINK: Clay = Clay {
    top: Color32::from_rgb(0xFF, 0xB9, 0xCB),
    bottom: Color32::from_rgb(0xF2, 0x8D, 0xA6),
    lip: Color32::from_rgb(0xD8, 0x6F, 0x8A),
    lip_height: 3.0,
    gloss: 150,
    shadow: true,
};
pub const CREAM: Clay = Clay {
    top: Color32::from_rgb(0xFF, 0xFD, 0xF7),
    bottom: Color32::from_rgb(0xFF, 0xF3, 0xDF),
    lip: Color32::from_rgb(0xE6, 0xD7, 0xBE),
    lip_height: 3.0,
    gloss: 0,
    shadow: true,
};
pub const CREAM_BUTTON: Clay = Clay {
    lip: Color32::from_rgb(0xD9, 0x84, 0x3C),
    gloss: 200,
    shadow: false,
    ..CREAM
};
pub const BLUE: Clay = Clay {
    top: Color32::from_rgb(0x9A, 0xD4, 0xF5),
    bottom: Color32::from_rgb(0x5A, 0xA6, 0xD6),
    lip: Color32::from_rgb(0x3F, 0x86, 0xB4),
    lip_height: 1.0,
    gloss: 140,
    shadow: false,
};
pub const GREEN: Clay = Clay {
    top: Color32::from_rgb(0xB4, 0xE0, 0x93),
    bottom: Color32::from_rgb(0x8C, 0xC6, 0x65),
    lip: Color32::from_rgb(0x6C, 0xA5, 0x48),
    lip_height: 2.0,
    gloss: 140,
    shadow: false,
};
pub const DISABLED: Clay = Clay {
    top: Color32::from_rgb(0xE6, 0xDC, 0xCA),
    bottom: Color32::from_rgb(0xD9, 0xCD, 0xB8),
    lip: Color32::from_rgb(0xC4, 0xB5, 0x9B),
    lip_height: 1.0,
    gloss: 0,
    shadow: false,
};

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |i: usize| {
        let (a, b) = (a.to_array()[i] as f32, b.to_array()[i] as f32);
        (a + (b - a) * t).round() as u8
    };
    Color32::from_rgba_premultiplied(ch(0), ch(1), ch(2), ch(3))
}

/// Points around a rounded rect, clockwise, each with its outward normal.
fn outline(rect: Rect, radius: f32) -> Vec<(Pos2, Vec2)> {
    const STEPS: usize = 10;
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let inner = rect.shrink(r);
    let corners = [
        (inner.left_top(), PI),
        (inner.right_top(), PI + FRAC_PI_2),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), FRAC_PI_2),
    ];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (center, start) in corners {
        for step in 0..=STEPS {
            let normal = Vec2::angled(start + FRAC_PI_2 * step as f32 / STEPS as f32);
            points.push((center + normal * r, normal));
        }
    }
    points
}

/// A rounded rect filled with a vertical gradient, with antialiased edges.
pub fn gradient_rect(rect: Rect, radius: f32, top: Color32, bottom: Color32) -> Shape {
    const FEATHER: f32 = 0.5;
    let color_at = |y: f32| mix(top, bottom, (y - rect.top()) / rect.height().max(1.0));

    let points = outline(rect, radius);
    let count = points.len() as u32;
    let mut mesh = epaint::Mesh::default();
    mesh.colored_vertex(rect.center(), color_at(rect.center().y));
    for (point, normal) in points {
        mesh.colored_vertex(point - normal * FEATHER, color_at(point.y));
        mesh.colored_vertex(point + normal * FEATHER, Color32::TRANSPARENT);
    }
    for i in 0..count {
        let (a, b) = (1 + i * 2, 1 + ((i + 1) % count) * 2);
        mesh.add_triangle(0, a, b);
        mesh.add_triangle(a, a + 1, b + 1);
        mesh.add_triangle(a, b + 1, b);
    }
    Shape::mesh(mesh)
}

/// Paints a clay body filling `rect`; the lip and shadow fall just below it.
pub fn paint_clay(painter: &Painter, rect: Rect, radius: f32, clay: Clay) {
    let lip = rect.translate(vec2(0.0, clay.lip_height));
    if clay.shadow {
        let shadow = epaint::Shadow {
            offset: vec2(0.0, 4.0),
            blur: 12.0,
            spread: 0.0,
            color: theme::SHADOW,
        };
        painter.add(Shape::mesh(shadow.tessellate(lip, radius)));
    }
    painter.add(gradient_rect(lip, radius, clay.lip, clay.lip));
    painter.add(gradient_rect(rect, radius, clay.top, clay.bottom));

    // Rim light along the top edge, fading out before the middle.
    let rim = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
    painter.with_clip_rect(rim.intersect(painter.clip_rect())).rect_stroke(
        rect.shrink(1.0),
        radius - 1.0,
        Stroke::new(1.5_f32, theme::white(200)),
    );
    if clay.gloss > 0 {
        let gloss = Rect::from_min_max(
            rect.min + vec2(4.0, 2.5),
            pos2(rect.right() - 4.0, rect.top() + rect.height() * 0.48),
        );
        painter.add(gradient_rect(
            gloss,
            radius - 3.0,
            theme::white(clay.gloss),
            theme::white(clay.gloss / 5),
        ));
    }
}

/// Paints a dashed line following a rounded rect.
pub fn dashed_outline(painter: &Painter, rect: Rect, radius: f32, stroke: Stroke) {
    let mut points: Vec<Pos2> = outline(rect, radius).into_iter().map(|(p, _)| p).collect();
    points.push(points[0]);
    painter.extend(Shape::dashed_line(&points, stroke, 7.0, 5.0));
}

/// Lays out `text` on one line, ending in "…" if it is wider than `max_width`.
pub fn one_line(
    painter: &Painter,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> Arc<egui::Galley> {
    // The invisible "draw as emoji" mark has no glyph and would show as a box.
    let text = text.replace('\u{fe0f}', "");
    let mut job = egui::text::LayoutJob::simple_singleline(text, font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width);
    painter.layout_job(job)
}

/// A clay push button. The body sinks onto its lip while pressed.
pub fn clay_button(
    ui: &mut Ui,
    text: &str,
    clay: Clay,
    text_color: Color32,
    size: Vec2,
    font_size: f32,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), bold(font_size), text_color);
    let size = vec2(size.x.max(galley.size().x + 32.0), size.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, text));

    let mut look = clay;
    let mut body = rect;
    if response.is_pointer_button_down_on() {
        let sink = (look.lip_height - 1.0).max(0.0);
        body = body.translate(vec2(0.0, sink));
        look.lip_height -= sink;
    } else if response.hovered() {
        look.top = mix(look.top, Color32::WHITE, 0.35);
        look.bottom = mix(look.bottom, Color32::WHITE, 0.15);
    }
    let radius = (size.y * 0.42).min(16.0);
    paint_clay(ui.painter(), body, radius, look);
    if response.has_focus() {
        focus_ring(ui.painter(), body, radius);
    }
    ui.painter()
        .galley(body.center() - galley.size() / 2.0, galley, text_color);
    response
}

/// A button that can't be used right now; `text` says why.
pub fn disabled_button(ui: &mut Ui, text: &str, size: Vec2, font_size: f32) {
    let color = theme::COLOR_ON_DISABLED;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), bold(font_size), color);
    let size = vec2(size.x.max(galley.size().x + 32.0), size.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, text));
    paint_clay(ui.painter(), rect, (size.y * 0.42).min(16.0), DISABLED);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
}

pub fn focus_ring(painter: &Painter, rect: Rect, radius: f32) {
    painter.rect_stroke(
        rect.expand(2.0),
        radius + 2.0,
        Stroke::new(2.0_f32, theme::COLOR_TITLE),
    );
}

/// The small round "×" used to dismiss a notice.
pub fn dismiss_button(ui: &mut Ui, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, "Dismiss"));
    if response.hovered() {
        ui.painter()
            .circle_filled(rect.center(), 13.0, Color32::from_black_alpha(18));
    }
    if response.has_focus() {
        focus_ring(ui.painter(), rect.shrink(3.0), 12.0);
    }
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, "×", bold(18.0), color);
    response
}

/// A colored pill label, no wider than `max_width`.
pub fn chip(ui: &mut Ui, text: &str, fill: Color32, color: Color32, max_width: f32) -> Response {
    let galley = one_line(ui.painter(), text, bold(12.5), color, max_width - 24.0);
    let (rect, response) =
        ui.allocate_exact_size(galley.size() + vec2(24.0, 10.0), Sense::hover());
    let clay = Clay {
        top: mix(fill, Color32::WHITE, 0.45),
        bottom: fill,
        lip: mix(fill, color, 0.28),
        lip_height: 1.5,
        gloss: 120,
        shadow: false,
    };
    paint_clay(ui.painter(), rect, rect.height() / 2.0, clay);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// A gel checkbox drawn at `rect`.
pub fn clay_checkbox(ui: &Ui, rect: Rect, id: egui::Id, checked: &mut bool, label: &str) {
    let response = ui.interact(rect.expand(5.0), id, Sense::click());
    if response.clicked() {
        *checked = !*checked;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, *checked, label)
    });
    if *checked {
        paint_clay(ui.painter(), rect, 6.0, BLUE);
        let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
        ui.painter().add(Shape::line(
            vec![at(0.25, 0.52), at(0.43, 0.70), at(0.76, 0.32)],
            Stroke::new(2.4_f32, theme::COLOR_ON_BLUE),
        ));
    } else {
        ui.painter().rect(
            rect,
            6.0,
            theme::COLOR_WELL,
            Stroke::new(1.5_f32, theme::COLOR_SURFACE_BORDER),
        );
    }
    if response.has_focus() {
        focus_ring(ui.painter(), rect, 6.0);
    }
}
