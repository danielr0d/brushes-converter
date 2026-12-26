use super::{App, Notice};
use crate::error::Result;
use crate::formats::{abr, folder, krita, procreate};
use crate::schema::BrushSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Abr,
    Brushset,
    KritaBundle,
    Folder,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 4] = [
        ExportFormat::Abr,
        ExportFormat::Brushset,
        ExportFormat::KritaBundle,
        ExportFormat::Folder,
    ];

    /// Name of the app (or kind of output) the format is for.
    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Abr => "Photoshop",
            ExportFormat::Brushset => "Procreate",
            ExportFormat::KritaBundle => "Krita",
            ExportFormat::Folder => "PNG folder",
        }
    }

    /// Whether exported brushes keep their secondary texture image.
    fn keeps_texture(self) -> bool {
        matches!(self, ExportFormat::Brushset | ExportFormat::Folder)
    }

    /// File extension, or `None` when the export target is a directory.
    pub fn extension(self) -> Option<&'static str> {
        match self {
            ExportFormat::Abr => Some("abr"),
            ExportFormat::Brushset => Some("brushset"),
            ExportFormat::KritaBundle => Some("bundle"),
            ExportFormat::Folder => None,
        }
    }

    fn pick_destination(self, stem: &str) -> Option<PathBuf> {
        match self.extension() {
            Some(ext) => rfd::FileDialog::new()
                .set_file_name(format!("{stem}.{ext}"))
                .add_filter(self.label(), &[ext])
                .save_file(),
            None => rfd::FileDialog::new()
                .set_title("Choose export folder")
                .pick_folder(),
        }
    }

    fn write(self, brush_set: &BrushSet, path: &Path) -> Result<()> {
        match self {
            ExportFormat::Abr => abr::export(brush_set, path),
            ExportFormat::Brushset => procreate::export(brush_set, path),
            ExportFormat::KritaBundle => krita::export(brush_set, path),
            ExportFormat::Folder => folder::export(brush_set, path),
        }
    }
}

impl App {
    pub(super) fn selected_count(&self) -> usize {
        self.selected.iter().filter(|&&s| s).count()
    }

    /// Builds a `BrushSet` containing only the checked brushes, or `None` if
    /// nothing is selected (exporting an empty set would be a silent no-op).
    fn build_export_set(&self) -> Option<BrushSet> {
        let brush_set = self.brush_set.as_ref()?;
        let brushes: Vec<_> = brush_set
            .brushes
            .iter()
            .zip(&self.selected)
            .filter(|(_, &selected)| selected)
            .map(|(brush, _)| brush.clone())
            .collect();
        if brushes.is_empty() {
            None
        } else {
            Some(BrushSet::new(brushes))
        }
    }

    /// Asks where to save, then exports the checked brushes there.
    pub(super) fn export_selected(&mut self) {
        let stem = self
            .source
            .as_ref()
            .and_then(|source| Path::new(&source.file_name).file_stem())
            .map_or("export".into(), |stem| stem.to_string_lossy().into_owned());
        if let Some(path) = self.export_format.pick_destination(&stem) {
            self.export_to(&path);
        }
    }

    /// Exports the checked brushes to `path` in the current format.
    pub fn export_to(&mut self, path: &Path) {
        let Some(brush_set) = self.build_export_set() else {
            return;
        };
        self.notice = Some(match self.export_format.write(&brush_set, path) {
            Ok(()) => Notice::Exported {
                count: brush_set.brushes.len(),
                path: path.to_path_buf(),
                without_texture: if self.export_format.keeps_texture() {
                    0
                } else {
                    brush_set.brushes.iter().filter(|b| b.grain.is_some()).count()
                },
            },
            Err(err) => Notice::Error(format!("Couldn’t export — {err}")),
        });
    }
}
