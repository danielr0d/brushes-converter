mod clay;
mod decor;
mod export;
mod theme;
mod views;

pub use theme::apply_style;

use crate::error::ConverterError;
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

/// Outcome of the last action, shown until dismissed or replaced.
enum Notice {
    Exported {
        count: usize,
        path: PathBuf,
        /// How many brushes had a texture the format can't carry yet.
        without_texture: usize,
    },
    /// The file loaded, but not everything in it could be kept as is.
    Warning(String),
    Error(String),
}

pub struct App {
    brush_set: Option<BrushSet>,
    source: Option<Source>,
    textures: Vec<egui::TextureHandle>,
    selected: Vec<bool>,
    /// Index of the brush shown in the details panel.
    focused: usize,
    notice: Option<Notice>,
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
            notice: None,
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

fn import_error_message(path: &Path, err: &ConverterError) -> String {
    let name = display_name(path);
    match err {
        ConverterError::UnknownFormat(_) => {
            format!("Can’t read “{name}” — it isn’t a brush file I know.")
        }
        err => format!("Can’t read “{name}” — {err}"),
    }
}

impl App {
    fn load(&mut self, ctx: &egui::Context, path: PathBuf, bytes: Vec<u8>) {
        match formats::import_auto(&path, &bytes) {
            Ok(brush_set) => {
                self.textures = brush_set
                    .brushes
                    .iter()
                    .enumerate()
                    .map(|(i, brush)| {
                        ctx.load_texture(
                            format!("brush-tip-{i}"),
                            brush.to_preview(theme::COLOR_INK, PREVIEW_SIZE),
                            egui::TextureOptions::LINEAR,
                        )
                    })
                    .collect();
                self.source = Some(Source {
                    file_name: display_name(&path),
                    format: formats::detect(&path),
                });
                self.selected = vec![true; brush_set.brushes.len()];
                self.focused = 0;
                self.notice = (!brush_set.warnings.is_empty())
                    .then(|| Notice::Warning(brush_set.warnings.join(" ")));
                self.brush_set = Some(brush_set);
            }
            Err(err) => self.notice = Some(Notice::Error(import_error_message(&path, &err))),
        }
    }

    fn read_and_load(&mut self, ctx: &egui::Context, path: PathBuf) {
        // Unsupported files are turned away by name, before reading them.
        if formats::detect(&path).is_none() {
            let err = ConverterError::UnknownFormat(path.display().to_string());
            self.notice = Some(Notice::Error(import_error_message(&path, &err)));
            return;
        }
        match std::fs::read(&path) {
            Ok(bytes) => self.load(ctx, path, bytes),
            Err(err) => {
                self.notice = Some(Notice::Error(import_error_message(&path, &err.into())))
            }
        }
    }

    fn open_file_dialog(&mut self, ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .set_title("Open brush file")
            .add_filter(
                "Brush files",
                &["brush", "brushset", "abr", "sut", "kpp", "bundle"],
            )
            .add_filter("All files", &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.read_and_load(ctx, path);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            if let Some(path) = file.path.clone() {
                self.read_and_load(ctx, path);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_files_get_a_friendly_message() {
        let mut app = App::default();
        app.read_and_load(&egui::Context::default(), PathBuf::from("/tmp/notes.pdf"));
        let Some(Notice::Error(message)) = &app.notice else {
            panic!("expected an error notice");
        };
        assert_eq!(
            message,
            "Can’t read “notes.pdf” — it isn’t a brush file I know."
        );
    }
}
