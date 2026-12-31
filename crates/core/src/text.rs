use serde::{Deserialize, Serialize};

/// Text mode matching CorelDRAW workflow (Stage 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextKind {
    #[default]
    Artistic,
    Paragraph,
    TextOnPath,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextMeta {
    pub content: String,
    pub font_family: String,
    pub font_size_pt: f64,
    pub kind: TextKind,
}

impl Default for TextMeta {
    fn default() -> Self {
        Self {
            content: "Текст".to_string(),
            font_family: "Inter".to_string(),
            font_size_pt: 24.0,
            kind: TextKind::Artistic,
        }
    }
}
