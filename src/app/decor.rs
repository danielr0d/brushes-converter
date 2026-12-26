//! Purely decorative shapes: flowers, sparkles, bubbles, clouds.

use super::clay::gradient_rect;
use super::theme;
use eframe::egui::{
    epaint, pos2, vec2, Color32, Context, Id, LayerId, Order, Painter, Pos2, Rect, Shape, Stroke,
    Vec2,
};
use std::f32::consts::PI;

pub fn flower(painter: &Painter, center: Pos2, size: f32, petal: Color32) {
    let r = size * 0.19;
    for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
        let at = center + vec2(dx, dy) * size * 0.25;
        painter.circle_filled(at, r, petal);
        painter.circle_filled(at - vec2(r, r) * 0.3, r * 0.35, theme::white(150));
    }
    painter.circle_filled(center, size * 0.16, theme::COLOR_POLLEN);
}

/// A four-pointed Y2K star.
pub fn sparkle(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let mut mesh = epaint::Mesh::default();
    mesh.colored_vertex(center, color);
    for i in 0..8 {
        let r = if i % 2 == 0 { radius } else { radius * 0.24 };
        mesh.colored_vertex(center + Vec2::angled(PI * i as f32 / 4.0) * r, color);
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 8);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn bubble(painter: &Painter, center: Pos2, radius: f32) {
    let rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    painter.add(gradient_rect(
        rect,
        radius,
        theme::white(110),
        theme::white(30),
    ));
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.2_f32, theme::white(170)),
    );
    painter.circle_filled(
        center - vec2(radius, radius) * 0.38,
        radius * 0.17,
        theme::white(210),
    );
}

/// The window background: a sky gradient with bubbles and sparkles.
pub fn sky(painter: &Painter, rect: Rect) {
    let painter = &painter.with_clip_rect(rect);
    painter.add(gradient_rect(
        rect.expand(1.0),
        0.0,
        theme::COLOR_BG,
        theme::COLOR_BG_BOTTOM,
    ));
    let at = |x: f32, y: f32| rect.lerp_inside(vec2(x, y));
    bubble(painter, at(0.02, 0.80), 34.0);
    bubble(painter, at(0.98, 0.16), 26.0);
    bubble(painter, at(0.97, 0.93), 44.0);
    sparkle(painter, at(0.015, 0.30), 9.0, theme::white(230));
    sparkle(painter, at(0.985, 0.55), 8.0, theme::white(230));
}

/// Scalloped edge hanging below the header, drawn over the content.
pub fn scallops(ctx: &Context, header: Rect, color: Color32) {
    let painter = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("header_scallops")));
    let clip = Rect::from_min_max(
        pos2(header.left(), header.bottom() - 1.0),
        pos2(header.right(), header.bottom() + 20.0),
    );
    let painter = painter.with_clip_rect(clip);
    let mut x = header.left() + 12.0;
    while x < header.right() + 22.0 {
        painter.add(epaint::EllipseShape::filled(
            pos2(x, header.bottom()),
            vec2(22.0, 14.0),
            color,
        ));
        x += 34.0;
    }
}

/// A cloud with an upward arrow, for the drop zone.
pub fn upload_cloud(painter: &Painter, center: Pos2) {
    let puffs = [(-17.0, 8.0, 13.0), (-6.0, -3.0, 16.0), (11.0, 0.0, 14.0), (21.0, 9.0, 11.0)];
    let base = Rect::from_center_size(center + vec2(1.0, 13.0), vec2(54.0, 18.0));
    for (offset, color) in [(3.0, theme::COLOR_CLOUD_LIP), (0.0, theme::COLOR_HEADER)] {
        let down = vec2(0.0, offset);
        for (x, y, r) in puffs {
            painter.circle_filled(center + vec2(x, y) + down, r, color);
        }
        painter.rect_filled(base.translate(down), 9.0, color);
    }
    painter.circle_filled(center + vec2(-11.0, -10.0), 4.0, theme::white(200));

    let stroke = Stroke::new(3.5_f32, theme::COLOR_TITLE);
    let at = |x: f32, y: f32| center + vec2(x, y);
    painter.line_segment([at(0.0, 15.0), at(0.0, -2.0)], stroke);
    painter.add(Shape::line(vec![at(-7.0, 4.0), at(0.0, -3.0), at(7.0, 4.0)], stroke));
}
