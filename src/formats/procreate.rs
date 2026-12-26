//! Procreate `.brush` (single brush) / `.brushset` (multiple brushes)
//! importer.
//!
//! Both are ZIP archives. A `.brush` has its payload at the archive root
//! (`Brush.archive`, `Shape.png`, optionally `Grain.png`). A `.brushset` has
//! one such group per brush, each under a `<UUID>/` directory. `Brush.archive`
//! is an NSKeyedArchiver-encoded binary plist (see `crate::nskeyed`) holding
//! ~170 flat scalar dynamics keys plus a `name` string.
//!
//! A brush using a shape that ships with Procreate has no `Shape.png`, only
//! the shape's file name in `bundledShapePath`; `procreate_shapes` redraws the
//! ones it can and the rest are skipped with a warning.

use crate::error::{ConverterError, Result};
use crate::nskeyed::{self, ValueExt};
use crate::formats::procreate_shapes::built_in_shape;
use crate::schema::{BrushSet, IntermediateBrush, RasterImage, STAND_IN_TIP};
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Default)]
struct BrushFiles {
    archive: Option<usize>,
    shape: Option<usize>,
    grain: Option<usize>,
}

pub fn import(bytes: &[u8]) -> Result<BrushSet> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;

    // Pass 1: group entries by their containing directory ("" for a
    // single .brush's root-level files, "<UUID>" per brush in a .brushset).
    // Insertion order is preserved (a plain Vec keyed by first-seen index)
    // so brushes come out in the same order they appear in the archive.
    let mut order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, BrushFiles> = BTreeMap::new();
    for i in 0..zip.len() {
        let name = zip.by_index(i)?.name().to_string();
        let (dir, base) = match name.rsplit_once('/') {
            Some((d, b)) => (d.to_string(), b.to_string()),
            None => (String::new(), name.clone()),
        };
        if !groups.contains_key(&dir) {
            order.push(dir.clone());
        }
        let entry = groups.entry(dir).or_default();
        match base.as_str() {
            "Brush.archive" => entry.archive = Some(i),
            "Shape.png" => entry.shape = Some(i),
            "Grain.png" => entry.grain = Some(i),
            _ => {}
        }
    }

    let mut brushes = Vec::new();
    let mut redrawn = 0;
    let mut skipped = Vec::new();
    for dir in &order {
        let files = &groups[dir];
        let Some(archive_idx) = files.archive else {
            continue; // not a brush group (e.g. a top-level QuickLook/ folder)
        };
        // Folders inside a brush's own hold its "reset to default" copy
        // (`Reset/`) or the second half of a dual brush, not more brushes.
        let nested = dir.match_indices('/').map(|(i, _)| &dir[..i]).chain(
            (!dir.is_empty()).then_some(""),
        );
        if nested
            .into_iter()
            .any(|parent| groups.get(parent).is_some_and(|g| g.archive.is_some()))
        {
            continue;
        }

        let root = nskeyed::decode_root(&read_entry(&mut zip, archive_idx)?)?;
        let mut stand_in = None;
        let tip = match files.shape {
            Some(idx) => decode_png(&read_entry(&mut zip, idx)?)?,
            None => {
                let shape = root.field_str("bundledShapePath").unwrap_or_default();
                let Some(tip) = built_in_shape(shape) else {
                    skipped.push(root.field_str("name").unwrap_or("Untitled Brush").to_string());
                    continue;
                };
                stand_in = Some(shape.to_string());
                redrawn += 1;
                tip
            }
        };
        let grain = match files.grain {
            Some(idx) => Some(decode_png(&read_entry(&mut zip, idx)?)?),
            None => None,
        };

        let inverted = |key, image| match root.field_bool(key) {
            Some(true) => invert(image),
            _ => image,
        };
        let tip = inverted("shapeInverted", tip);
        let grain = grain.map(|grain| inverted("textureInverted", grain));

        let mut brush = brush_from_archive(&root, tip, grain);
        // The images already have these applied.
        for key in ["shapeInverted", "textureInverted"] {
            if let Some(flag) = brush.extra.get_mut(key) {
                *flag = false.into();
            }
        }
        if let Some(shape) = stand_in {
            brush.extra.insert(STAND_IN_TIP.to_string(), shape.into());
        }
        brushes.push(brush);
    }

    if brushes.is_empty() {
        return Err(ConverterError::Malformed(if skipped.is_empty() {
            "no Brush.archive found in Procreate file".into()
        } else {
            "its brushes use shapes that only exist inside Procreate, not in the file".into()
        }));
    }

    let mut brush_set = BrushSet::new(brushes);
    if redrawn > 0 {
        brush_set.warnings.push(format!(
            "{redrawn} of {} use a shape built into Procreate, redrawn here as a close match.",
            brush_set.brushes.len()
        ));
    }
    if !skipped.is_empty() {
        brush_set.warnings.push(format!(
            "Left out, because their shape only exists inside Procreate: {}.",
            skipped.join(", ")
        ));
    }
    Ok(brush_set)
}

fn invert(mut image: RasterImage) -> RasterImage {
    for pixel in image.rgba.chunks_exact_mut(4) {
        for channel in &mut pixel[..3] {
            *channel = 255 - *channel;
        }
    }
    image
}

fn read_entry(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, index: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    zip.by_index(index)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Writes `brush_set` as a `.brushset` archive: one `<UUID>/` directory per
/// brush holding `Brush.archive`, `Shape.png`, and an optional `Grain.png` —
/// the same shape [`import`] reads back. `Brush.archive` is our own
/// self-consistent NSKeyedArchiver encoding (see [`nskeyed::encode_root`]),
/// not verified against a real Procreate install.
pub fn export(brush_set: &BrushSet, path: &Path) -> Result<()> {
    std::fs::write(path, export_bytes(brush_set)?)?;
    Ok(())
}

pub fn export_bytes(brush_set: &BrushSet) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut zip = ZipWriter::new(Cursor::new(&mut buf));
    let options = SimpleFileOptions::default();

    for brush in &brush_set.brushes {
        let dir = uuid::Uuid::new_v4().to_string();

        zip.start_file(format!("{dir}/Brush.archive"), options)?;
        zip.write_all(&archive_bytes(brush)?)?;

        zip.start_file(format!("{dir}/Shape.png"), options)?;
        zip.write_all(&encode_png(&brush.tip)?)?;

        if let Some(grain) = &brush.grain {
            zip.start_file(format!("{dir}/Grain.png"), options)?;
            zip.write_all(&encode_png(grain)?)?;
        }
    }

    zip.finish()?;
    Ok(buf)
}

fn archive_bytes(brush: &IntermediateBrush) -> Result<Vec<u8>> {
    let mut fields = brush.extra.clone();
    fields.remove(STAND_IN_TIP); // ours, not Procreate's

    let carry_forward = |fields: &serde_json::Map<String, serde_json::Value>,
                          key: &str,
                          enabled: bool| {
        if !enabled {
            return 0.0;
        }
        fields
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|&v| v > 0.0)
            .unwrap_or(1.0)
    };
    let pressure_size = carry_forward(&fields, "dynamicsPressureSize", brush.pressure_sensitive_size);
    let pressure_opacity = carry_forward(&fields, "dynamicsPressureOpacity", brush.pressure_sensitive_opacity);

    fields.insert("name".to_string(), brush.name.clone().into());
    fields.insert("shapeAngle".to_string(), (brush.angle_deg as f64).to_radians().into());
    fields.insert("shapeRoundness".to_string(), ((brush.roundness_pct as f64) / 100.0).into());
    fields.insert("plotSpacing".to_string(), ((brush.spacing_pct as f64) / 100.0).into());
    fields.insert("dynamicsPressureSize".to_string(), pressure_size.into());
    fields.insert("dynamicsPressureOpacity".to_string(), pressure_opacity.into());

    nskeyed::encode_root(&fields)
}

fn encode_png(image: &RasterImage) -> Result<Vec<u8>> {
    let buf = image::RgbaImage::from_raw(image.width, image.height, image.rgba.clone())
        .ok_or_else(|| ConverterError::Malformed("raster buffer length doesn't match its width/height".into()))?;
    let mut out = Vec::new();
    buf.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)?;
    Ok(out)
}

fn decode_png(bytes: &[u8]) -> Result<RasterImage> {
    let img = image::load_from_memory(bytes)?.into_rgba8();
    let (width, height) = img.dimensions();
    Ok(RasterImage {
        width,
        height,
        rgba: img.into_raw(),
    })
}

fn brush_from_archive(
    root: &plist::Value,
    tip: RasterImage,
    grain: Option<RasterImage>,
) -> IntermediateBrush {
    let name = root
        .field_str("name")
        .unwrap_or("Untitled Brush")
        .to_string();

    let shape_angle_rad = root.field_f64("shapeAngle").unwrap_or(0.0);
    let shape_roundness = root.field_f64("shapeRoundness").unwrap_or(1.0);
    let plot_spacing = root.field_f64("plotSpacing").unwrap_or(0.0);
    let pressure_size = root.field_f64("dynamicsPressureSize").unwrap_or(0.0);
    let pressure_opacity = root.field_f64("dynamicsPressureOpacity").unwrap_or(0.0);

    let extra = nskeyed::to_json_object(root);

    IntermediateBrush {
        name,
        diameter_px: tip.width as f32,
        tip,
        grain,
        angle_deg: shape_angle_rad.to_degrees() as f32,
        roundness_pct: (shape_roundness * 100.0) as f32,
        spacing_pct: (plot_spacing * 100.0) as f32,
        interpolate: true,
        flip_x: false,
        flip_y: false,
        pressure_sensitive_size: pressure_size > 0.0,
        pressure_sensitive_opacity: pressure_opacity > 0.0,
        extra,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(name: &str, shape: Option<&str>) -> Vec<u8> {
        let mut fields = serde_json::Map::new();
        fields.insert("name".into(), name.into());
        if let Some(shape) = shape {
            fields.insert("bundledShapePath".into(), shape.into());
        }
        nskeyed::encode_root(&fields).unwrap()
    }

    fn png() -> Vec<u8> {
        encode_png(&RasterImage { width: 2, height: 2, rgba: vec![255; 16] }).unwrap()
    }

    fn zip_of(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut buf = Vec::new();
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        for (name, bytes) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        buf
    }

    fn names(set: &BrushSet) -> Vec<&str> {
        set.brushes.iter().map(|b| b.name.as_str()).collect()
    }

    #[test]
    fn redraws_built_in_shapes_and_skips_the_ones_it_cannot() {
        let set = import(&zip_of(&[
            ("A/Brush.archive", archive("Hearts", Some("Brush-Preset-Hard.png"))),
            ("A/Grain.png", png()),
            ("B/Brush.archive", archive("Stamp", Some("Acrylic-Stamp-6.jpg"))),
            ("C/Brush.archive", archive("Star", None)),
            ("C/Shape.png", png()),
        ]))
        .unwrap();

        assert_eq!(names(&set), ["Hearts", "Star"]);
        assert!(set.brushes[0].grain.is_some());
        assert!(set.brushes[0].extra.contains_key(STAND_IN_TIP));
        assert!(!set.brushes[1].extra.contains_key(STAND_IN_TIP));
        assert_eq!(set.warnings.len(), 2);
        assert!(set.warnings[0].starts_with("1 of 2"));
        assert!(set.warnings[1].contains("Stamp"));
    }

    #[test]
    fn folders_inside_a_brush_are_not_brushes() {
        let set = import(&zip_of(&[
            ("A/Reset/Brush.archive", archive("Old", None)),
            ("A/Reset/Shape.png", png()),
            ("A/Brush.archive", archive("Current", None)),
            ("A/Shape.png", png()),
        ]))
        .unwrap();
        assert_eq!(names(&set), ["Current"]);

        let single = import(&zip_of(&[
            ("Reset/Brush.archive", archive("Old", None)),
            ("Brush.archive", archive("Current", None)),
            ("Shape.png", png()),
        ]))
        .unwrap();
        assert_eq!(names(&single), ["Current"]);
    }

    #[test]
    fn applies_the_inverted_flags_once() {
        let mut fields = serde_json::Map::new();
        fields.insert("name".into(), "Pixel".into());
        fields.insert("shapeInverted".into(), true.into());
        fields.insert("textureInverted".into(), true.into());
        let bytes = zip_of(&[
            ("Brush.archive", nskeyed::encode_root(&fields).unwrap()),
            ("Shape.png", png()),
            ("Grain.png", png()),
        ]);

        let imported = import(&bytes).unwrap();
        let again = import(&export_bytes(&imported).unwrap()).unwrap();
        for set in [imported, again] {
            assert_eq!(set.brushes[0].tip.rgba[..4], [0, 0, 0, 255]);
            assert_eq!(set.brushes[0].grain.as_ref().unwrap().rgba[..4], [0, 0, 0, 255]);
        }
    }

    #[test]
    fn explains_when_no_brush_can_be_redrawn() {
        let bytes = zip_of(&[("Brush.archive", archive("Stamp", Some("Acrylic-Stamp-6.jpg")))]);
        let Err(err) = import(&bytes) else {
            panic!("expected an error");
        };
        assert!(err.to_string().contains("only exist inside Procreate"));
    }
}
