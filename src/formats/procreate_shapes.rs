//! Stand-ins for the shapes that ship inside Procreate.
//!
//! A brush using one of those stores only its file name
//! (`bundledShapePath`), never the image. The geometric ones are simple
//! enough to redraw; proportions were matched by eye against the stroke
//! thumbnails real brushes carry, so these are approximations. Shapes made
//! from scans or photos can't be recreated and return `None`.

use crate::schema::RasterImage;

const SIZE: u32 = 512;

/// Redraws a built-in shape, white on black like Procreate's own.
pub fn built_in_shape(file_name: &str) -> Option<RasterImage> {
    // Each closure maps a point, in units of the tip's half-size with the
    // origin at its center, to an ink coverage from 0 to 1.
    let coverage: fn(f32, f32) -> f32 = match file_name {
        "Brush-Preset-Hard.png" => |x, y| edge(circle(x, y, 0.96)),
        "Brush-Preset-Medium-Hard.png" => |x, y| falloff(x, y, 0.8),
        "Brush-Preset-Medium.png" => |x, y| falloff(x, y, 0.6),
        "Brush-Small-Point.png" => |x, y| edge(circle(x, y, 0.3)),
        "Brush-Preset-Oval.png" => |x, y| edge(circle(x, y / 0.5, 0.96) * 0.5),
        "Brush-Preset-Slim-Oval.png" => |x, y| edge(circle(x, y / 0.25, 0.96) * 0.25),
        "Brush-Preset-Hexagon.png" => |x, y| {
            let (x, y) = (x.abs(), y.abs());
            let half_height = 0.96 * 3f32.sqrt() / 2.0;
            edge((x * 3f32.sqrt() / 2.0 + y / 2.0).max(y) - half_height)
        },
        // A slanted nib.
        "Brush-Calligraphy-1.png" => |x, y| {
            let (along, across) = ((x - y) * 0.5f32.sqrt(), (x + y) * 0.5f32.sqrt());
            edge((along.abs() - 0.92).max(across.abs() - 0.14))
        },
        // Two touching translucent discs.
        "Brush-Artery-Bokeh.png" => |x, y| {
            let lower = 0.8 * edge(circle(x + 0.35, y - 0.46, 0.5));
            let upper = 0.55 * edge(circle(x - 0.35, y + 0.46, 0.5));
            lower.max(upper)
        },
        _ => return None,
    };

    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for row in 0..SIZE {
        for column in 0..SIZE {
            let at = |pixel: u32| (pixel as f32 + 0.5) / (SIZE as f32 / 2.0) - 1.0;
            let value = (coverage(at(column), at(row)) * 255.0).round() as u8;
            rgba.extend_from_slice(&[value, value, value, 255]);
        }
    }
    Some(RasterImage {
        width: SIZE,
        height: SIZE,
        rgba,
    })
}

/// Signed distance to a circle around the origin.
fn circle(x: f32, y: f32, radius: f32) -> f32 {
    x.hypot(y) - radius
}

/// Turns a signed distance into an antialiased edge about a pixel wide.
fn edge(distance: f32) -> f32 {
    (0.5 - distance * SIZE as f32 / 2.0).clamp(0.0, 1.0)
}

/// A disc that is solid up to `solid` and fades out towards the rim.
fn falloff(x: f32, y: f32, solid: f32) -> f32 {
    let t = ((0.96 - x.hypot(y)) / (0.96 - solid)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(shape: &RasterImage, x: u32, y: u32) -> u8 {
        shape.rgba[((y * shape.width + x) * 4) as usize]
    }

    #[test]
    fn hard_round_is_a_solid_disc_with_clear_corners() {
        let shape = built_in_shape("Brush-Preset-Hard.png").unwrap();
        assert_eq!(value(&shape, 256, 256), 255);
        assert_eq!(value(&shape, 30, 256), 255);
        assert_eq!(value(&shape, 0, 0), 0);
    }

    #[test]
    fn hexagon_points_sideways() {
        let shape = built_in_shape("Brush-Preset-Hexagon.png").unwrap();
        assert_eq!(value(&shape, 20, 256), 255);
        assert_eq!(value(&shape, 256, 20), 0);
    }

    #[test]
    fn scanned_shapes_are_not_faked() {
        assert!(built_in_shape("Acrylic-Stamp-6.jpg").is_none());
    }
}
