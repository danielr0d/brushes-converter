mod clay;
mod decor;
mod export;
mod theme;
mod views;
mod widgets;

pub use theme::apply_style;

use crate::formats::{self, Format};
use crate::schema::BrushSet;
use eframe::egui;
use export::ExportFormat;
use std::path::{Path, PathBuf};

/// Longest side of the brush preview textures, in pixels.
const PREVIEW_SIZE: u32 = 160;

/// Where the loaded brushes came from.
struct Source {
    file_name: String,
    format: Option<Format>,
}

pub struct App {
    brush_set: Option<BrushSet>,
    source: Option<Source>,
    textures: Vec<egui::TextureHandle>,
    selected: Vec<bool>,
    /// Index of the brush shown in the details panel.
    focused: usize,
    status: String,
    error: Option<String>,
    export_format: ExportFormat,
}

impl Default for App {
    fn default() -> Self {
        App {
            brush_set: None,
            source: None,
            textures: Vec::new(),
            selected: Vec::new(),
            focused: 0,
            status: "Drop a brush file here, or click \"Open file…\"".to_string(),
            error: None,
            export_format: ExportFormat::Abr,
        }
    }
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

impl App {
    pub(super) fn load(&mut self, ctx: &egui::Context, path: PathBuf, bytes: Vec<u8>) {
        match formats::import_auto(&path, &bytes) {
            Ok(brush_set) => {
                self.textures = brush_set
                    .brushes
                    .iter()
                    .enumerate()
                    .map(|(i, brush)| {
                        ctx.load_texture(
                            format!("brush-tip-{i}"),
                            brush.tip.to_preview(theme::COLOR_INK, PREVIEW_SIZE),
                            egui::TextureOptions::LINEAR,
                        )
                    })
                    .collect();
                self.status = format!(
                    "Loaded {} brush(es) from {}",
                    brush_set.brushes.len(),
                    path.display()
                );
                self.source = Some(Source {
                    file_name: display_name(&path),
                    format: formats::detect(&path),
                });
                self.selected = vec![true; brush_set.brushes.len()];
                self.focused = 0;
                self.error = None;
                self.brush_set = Some(brush_set);
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }

    pub(super) fn open_file_dialog(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Open brush file")
            .add_filter(
                "Brush files",
                &["brush", "brushset", "abr", "sut", "kpp", "bundle"],
            )
            .add_filter("All files", &["*"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read(&path) {
            Ok(bytes) => self.load(ctx, path, bytes),
            Err(err) => self.error = Some(err.to_string()),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            if let Some(path) = file.path.clone() {
                match std::fs::read(&path) {
                    Ok(bytes) => self.load(ctx, path, bytes),
                    Err(err) => self.error = Some(err.to_string()),
                }
            } else if let Some(bytes) = &file.bytes {
                self.load(ctx, PathBuf::from(&file.name), bytes.to_vec());
            }
        }

        self.header(ctx);
        if self.brush_set.is_some() {
            self.export_bar(ctx);
        } else {
            self.status_footer(ctx);
        }
        self.content(ctx);
    }
}
