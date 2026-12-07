#![forbid(unsafe_code)]
//! Craft print layout, bleed, and DPI validation engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PrintError {
    #[error("print DPI {0} below minimum 72")]
    DpiTooLow(u16),
    #[error("margins exceed paper dimensions")]
    InvalidMargins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperSize {
    A4,
    Letter,
    A3,
}

impl PaperSize {
    pub fn dimensions_mm(self) -> (u32, u32) {
        match self {
            Self::A4 => (210, 297),
            Self::Letter => (216, 279),
            Self::A3 => (297, 420),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrintJob {
    pub title: String,
    pub paper: PaperSize,
    pub margin_mm: u32,
    pub bleed_mm: u32,
    pub dpi: u16,
}

impl PrintJob {
    pub fn new(
        title: impl Into<String>,
        paper: PaperSize,
        margin_mm: u32,
        bleed_mm: u32,
        dpi: u16,
    ) -> Result<Self, PrintError> {
        if dpi < 72 {
            return Err(PrintError::DpiTooLow(dpi));
        }
        let (w, h) = paper.dimensions_mm();
        if margin_mm * 2 >= w || margin_mm * 2 >= h {
            return Err(PrintError::InvalidMargins);
        }
        Ok(Self {
            title: title.into(),
            paper,
            margin_mm,
            bleed_mm,
            dpi,
        })
    }

    pub fn printable_area_mm(&self) -> (u32, u32) {
        let (w, h) = self.paper.dimensions_mm();
        (w - self.margin_mm * 2, h - self.margin_mm * 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_job_printable_area_aaa() {
        // Arrange & Act
        let job = PrintJob::new("Brochure", PaperSize::A4, 15, 3, 300).unwrap();

        // Assert
        assert_eq!(job.printable_area_mm(), (180, 267));
    }

    #[test]
    fn test_low_dpi_and_excess_margins_fail_fast_aaa() {
        // Arrange & Act
        let low_dpi = PrintJob::new("Draft", PaperSize::A4, 10, 0, 36);
        let bad_margin = PrintJob::new("Huge", PaperSize::A4, 120, 0, 300);

        // Assert
        assert_eq!(low_dpi.err(), Some(PrintError::DpiTooLow(36)));
        assert_eq!(bad_margin.err(), Some(PrintError::InvalidMargins));
    }
}
