use eframe::egui;
use serde::{Deserialize, Serialize};

/// Key in [`IntermediateBrush::extra`] naming the built-in shape that the tip
/// stands in for, when the source file didn't include the real one.
pub const STAND_IN_TIP: &str = "standInTipFor";

/// A raster image kept as straight (non-premultiplied) RGBA8, used both for
/// GUI previews and as the source data for tip/grain rasters.
#[derive(Clone, Serialize, Deserialize)]
pub struct RasterImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RasterImage {
    /// Preview for the GUI: the stamp's mask painted in `ink`, cropped to its
    /// painted area, scaled down to fit `max_side`, and with its contrast
    /// stretched so the densest pixel is solid. Drawing the raw raster instead
    /// would hide the many tips that are white on transparency, thin or faint
    /// against a light background.
    pub fn to_preview(&self, ink: egui::Color32, max_side: u32) -> egui::ColorImage {
        let empty = || egui::ColorImage::new([1, 1], egui::Color32::TRANSPARENT);
        let Some(mask) = image::GrayImage::from_raw(self.width, self.height, self.to_alpha_mask())
        else {
            return empty();
        };
        let Some((x, y, width, height)) = painted_area(&mask) else {
            return empty();
        };

        let mut preview = image::imageops::crop_imm(&mask, x, y, width, height).to_image();
        let longest = width.max(height);
        if longest > max_side {
            let scaled = |side: u32| (side * max_side / longest).max(1);
            preview = image::imageops::thumbnail(&preview, scaled(width), scaled(height));
        }

        let peak = preview.pixels().map(|p| p[0]).max().unwrap_or(0).max(1) as f32;
        // A gamma below 1 darkens what shrinking a thin stroke washed out.
        let strengthen = |v: u8| ((v as f32 / peak).powf(0.6) * 255.0).round() as u8;
        let [r, g, b, _] = ink.to_array();
        let rgba: Vec<u8> = preview
            .pixels()
            .flat_map(|p| [r, g, b, strengthen(p[0])])
            .collect();
        let size = [preview.width() as usize, preview.height() as usize];
        egui::ColorImage::from_rgba_unmultiplied(size, &rgba)
    }

    /// Single-channel 8-bit buffer, one byte per pixel, row-major, suitable
    /// for a Photoshop-style sampled-brush mask. Uses the alpha channel when
    /// it carries information (i.e. the source is a stamp cut out on
    /// transparency); otherwise falls back to luminance.
    pub fn to_alpha_mask(&self) -> Vec<u8> {
        let has_alpha_variation = self.rgba.chunks_exact(4).any(|p| p[3] != 255);
        let mut out = Vec::with_capacity((self.width * self.height) as usize);
        for px in self.rgba.chunks_exact(4) {
            let value = if has_alpha_variation {
                px[3]
            } else {
                let (r, g, b) = (px[0] as u32, px[1] as u32, px[2] as u32);
                ((r * 299 + g * 587 + b * 114) / 1000) as u8
            };
            out.push(value);
        }
        out
    }

    /// This image's mask multiplied by `pattern`'s, stretched to cover it.
    fn masked_by(&self, pattern: &RasterImage) -> RasterImage {
        let pattern_mask = pattern.to_alpha_mask();
        let mut mask = self.to_alpha_mask();
        for (i, value) in mask.iter_mut().enumerate() {
            let (x, y) = (i as u32 % self.width, i as u32 / self.width);
            let (px, py) = (x * pattern.width / self.width, y * pattern.height / self.height);
            let coverage = pattern_mask[(py * pattern.width + px) as usize];
            *value = (*value as u32 * coverage as u32 / 255) as u8;
        }
        RasterImage::from_alpha_mask(self.width, self.height, &mask)
    }

    pub fn from_alpha_mask(width: u32, height: u32, mask: &[u8]) -> Self {
        let mut rgba = Vec::with_capacity(mask.len() * 4);
        for &v in mask {
            rgba.extend_from_slice(&[255, 255, 255, v]);
        }
        RasterImage { width, height, rgba }
    }
}

impl IntermediateBrush {
    /// Preview for the GUI (see [`RasterImage::to_preview`]). When the tip is
    /// only a stand-in for a shape built into Procreate, the pattern is what
    /// tells brushes apart, so it is shown inside the tip.
    pub fn to_preview(&self, ink: egui::Color32, max_side: u32) -> egui::ColorImage {
        match &self.grain {
            Some(grain) if self.has_stand_in_tip() => {
                self.tip.masked_by(grain).to_preview(ink, max_side)
            }
            _ => self.tip.to_preview(ink, max_side),
        }
    }

    fn has_stand_in_tip(&self) -> bool {
        self.extra.contains_key(STAND_IN_TIP)
    }
}

/// Bounds of the visible part of a mask as (x, y, width, height), or `None`
/// if it is blank.
fn painted_area(mask: &image::GrayImage) -> Option<(u32, u32, u32, u32)> {
    const VISIBLE: u8 = 4;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, pixel) in mask.enumerate_pixels() {
        if pixel[0] >= VISIBLE {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    (left <= right).then(|| (left, top, right - left + 1, bottom - top + 1))
}

/// Format-neutral representation of a single brush preset. Every importer
/// maps into this; every exporter maps out of a subset of it (each target
/// format only supports whatever dynamics fields it understands).
#[derive(Clone, Serialize, Deserialize)]
pub struct IntermediateBrush {
    pub name: String,

    /// Grayscale/alpha stamp raster (the shape that gets stamped along a stroke).
    pub tip: RasterImage,
    /// Optional secondary texture/grain raster.
    pub grain: Option<RasterImage>,

    /// Nominal tip diameter in pixels (derived from the tip raster's own
    /// dimensions, not a format's UI-normalized "size" slider).
    pub diameter_px: f32,
    /// Static rotation, in degrees.
    pub angle_deg: f32,
    /// Static roundness, 0-100 (100 = circular/uncompressed).
    pub roundness_pct: f32,
    /// Stamp spacing as a percentage of diameter.
    pub spacing_pct: f32,

    pub interpolate: bool,
    pub flip_x: bool,
    pub flip_y: bool,

    pub pressure_sensitive_size: bool,
    pub pressure_sensitive_opacity: bool,

    /// Every other format-specific dynamics field the importer could pull
    /// out, kept around for lossless-ish round-tripping and future format
    /// support, keyed by the source format's own field names.
    #[serde(default)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BrushSet {
    pub brushes: Vec<IntermediateBrush>,
    /// What the importer had to approximate or leave out, for the user.
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl BrushSet {
    pub fn new(brushes: Vec<IntermediateBrush>) -> Self {
        BrushSet {
            brushes,
            warnings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: egui::Color32 = egui::Color32::from_rgb(0x4B, 0x3F, 0x36);

    #[test]
    fn preview_paints_white_on_transparent_tips_in_ink() {
        let tip = RasterImage::from_alpha_mask(3, 1, &[255, 0, 255]);
        let preview = tip.to_preview(INK, 64);
        assert_eq!(preview.pixels, vec![INK, egui::Color32::TRANSPARENT, INK]);
    }

    #[test]
    fn preview_uses_luminance_for_opaque_tips() {
        let tip = RasterImage {
            width: 3,
            height: 1,
            rgba: [[255; 4], [0, 0, 0, 255], [255; 4]].concat(),
        };
        let preview = tip.to_preview(INK, 64);
        assert_eq!(preview.pixels, vec![INK, egui::Color32::TRANSPARENT, INK]);
    }

    #[test]
    fn preview_shrinks_large_tips_keeping_proportions() {
        let tip = RasterImage::from_alpha_mask(400, 100, &[255; 400 * 100]);
        assert_eq!(tip.to_preview(INK, 200).size, [200, 50]);
    }

    #[test]
    fn preview_crops_and_strengthens_faint_tips() {
        let mut mask = [0; 10 * 10];
        mask[44..46].fill(40);
        let preview = RasterImage::from_alpha_mask(10, 10, &mask).to_preview(INK, 64);
        assert_eq!(preview.size, [2, 1]);
        assert_eq!(preview.pixels, vec![INK, INK]);
    }

    #[test]
    fn masking_keeps_ink_only_where_both_have_it() {
        let tip = RasterImage::from_alpha_mask(4, 1, &[255, 255, 255, 0]);
        let pattern = RasterImage::from_alpha_mask(2, 1, &[0, 255]);
        assert_eq!(tip.masked_by(&pattern).to_alpha_mask(), [0, 0, 255, 0]);
    }

    #[test]
    fn preview_of_a_blank_tip_is_transparent() {
        let preview = RasterImage::from_alpha_mask(8, 8, &[0; 64]).to_preview(INK, 64);
        assert_eq!(preview.pixels, vec![egui::Color32::TRANSPARENT]);
    }
}
