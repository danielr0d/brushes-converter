pub mod abr;
pub mod csp;
pub mod folder;
pub mod krita;
pub mod procreate;
mod procreate_shapes;

use crate::error::{ConverterError, Result};
use crate::schema::BrushSet;
use std::path::Path;

/// Recognized source formats, detected by file extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Procreate,
    Abr,
    Krita,
    Csp,
}

impl Format {
    /// Name of the app the format belongs to.
    pub fn app_name(self) -> &'static str {
        match self {
            Format::Procreate => "Procreate",
            Format::Abr => "Photoshop",
            Format::Krita => "Krita",
            Format::Csp => "Clip Studio",
        }
    }
}

pub fn detect(path: &Path) -> Option<Format> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    match ext.as_str() {
        "brush" | "brushset" => Some(Format::Procreate),
        "abr" => Some(Format::Abr),
        "kpp" | "bundle" => Some(Format::Krita),
        "sut" => Some(Format::Csp),
        _ => None,
    }
}

/// Imports whatever brush file lives at `path`, dispatching by extension.
/// `bytes` must be the full file contents already read from `path` (the SQLite-based
/// CSP importer needs a real file path rather than an in-memory buffer, so both
/// are threaded through).
pub fn import_auto(path: &Path, bytes: &[u8]) -> Result<BrushSet> {
    match detect(path) {
        Some(Format::Procreate) => procreate::import(bytes),
        Some(Format::Abr) => abr::import(bytes),
        Some(Format::Krita) => krita::import(bytes),
        Some(Format::Csp) => csp::import(path),
        None => Err(ConverterError::UnknownFormat(
            path.display().to_string(),
        )),
    }
}
