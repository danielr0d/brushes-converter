use super::App;
use crate::formats::{abr, folder, krita, procreate};
use crate::schema::BrushSet;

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

    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Abr => "Photoshop (.abr)",
            ExportFormat::Brushset => "Procreate (.brushset)",
            ExportFormat::KritaBundle => "Krita bundle (.bundle)",
            ExportFormat::Folder => "Folder (PNG + settings.json)",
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
            Some(BrushSet { brushes })
        }
    }

    fn export_as_abr(&mut self) {
        let Some(brush_set) = self.build_export_set() else {
            self.error = Some("Select at least one brush to export".to_string());
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("export.abr")
            .add_filter("Photoshop Brush", &["abr"])
            .save_file()
        else {
            return;
        };
        match abr::export(&brush_set, &path) {
            Ok(()) => {
                self.status = format!("Exported to {}", path.display());
                self.error = None;
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }

    fn export_as_brushset(&mut self) {
        let Some(brush_set) = self.build_export_set() else {
            self.error = Some("Select at least one brush to export".to_string());
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("export.brushset")
            .add_filter("Procreate Brushset", &["brushset"])
            .save_file()
        else {
            return;
        };
        match procreate::export(&brush_set, &path) {
            Ok(()) => {
                self.status = format!("Exported to {}", path.display());
                self.error = None;
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }

    fn export_as_krita_bundle(&mut self) {
        let Some(brush_set) = self.build_export_set() else {
            self.error = Some("Select at least one brush to export".to_string());
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("export.bundle")
            .add_filter("Krita Resource Bundle", &["bundle"])
            .save_file()
        else {
            return;
        };
        match krita::export(&brush_set, &path) {
            Ok(()) => {
                self.status = format!("Exported to {}", path.display());
                self.error = None;
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }

    fn export_as_folder(&mut self) {
        let Some(brush_set) = self.build_export_set() else {
            self.error = Some("Select at least one brush to export".to_string());
            return;
        };
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Choose export folder")
            .pick_folder()
        else {
            return;
        };
        match folder::export(&brush_set, &dir) {
            Ok(()) => {
                self.status = format!("Exported to {}", dir.display());
                self.error = None;
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }

    pub(super) fn export_selected(&mut self) {
        match self.export_format {
            ExportFormat::Abr => self.export_as_abr(),
            ExportFormat::Brushset => self.export_as_brushset(),
            ExportFormat::KritaBundle => self.export_as_krita_bundle(),
            ExportFormat::Folder => self.export_as_folder(),
        }
    }
}
