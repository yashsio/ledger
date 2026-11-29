use std::path::Path;
use thiserror::Error;

use crate::models::{Invoice, Settings};

#[derive(Debug, Error)]
pub enum PdfExportError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("PDF generation failed: {0}")]
    Generation(String),
}

pub type PdfResult<T> = std::result::Result<T, PdfExportError>;

/// Trait for PDF invoice export. Implement this for different PDF backends.
/// To swap PDF libraries, implement this trait for the new library and
/// update the single factory call in main.rs.
pub trait PdfExporter {
    fn export_invoice(
        &self,
        invoice: &Invoice,
        settings: &Settings,
        output_path: &Path,
    ) -> PdfResult<()>;
}
