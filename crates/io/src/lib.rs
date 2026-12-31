//! Placeholder IO crate for Stage 8:
//! - Native `.vfg` project format (zstd + bincode/postcard)
//! - Export: SVG, PDF/X (CMYK + bleed + crop marks), DXF, HPGL/PLT, PNG/JPG
//! - Import: SVG, PDF, optional `libcdr` module

pub fn supported_import_formats() -> &'static [&'static str] {
    &["vfg", "svg", "pdf", "dxf", "png", "jpg", "webp"]
}
