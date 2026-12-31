use serde::{Deserialize, Serialize};

use crate::scene::Rgba;

/// Honest 4-channel CMYK color (0.0..=1.0 per channel) for print prepress.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cmyk {
    pub c: f64,
    pub m: f64,
    pub y: f64,
    pub k: f64,
}

impl Cmyk {
    pub fn from_rgba(rgba: Rgba) -> Self {
        let r = rgba.r as f64 / 255.0;
        let g = rgba.g as f64 / 255.0;
        let b = rgba.b as f64 / 255.0;
        let k = 1.0 - r.max(g).max(b);
        if (1.0 - k).abs() < 1e-6 {
            return Self { c: 0.0, m: 0.0, y: 0.0, k: 1.0 };
        }
        Self {
            c: (1.0 - r - k) / (1.0 - k),
            m: (1.0 - g - k) / (1.0 - k),
            y: (1.0 - b - k) / (1.0 - k),
            k,
        }
    }

    pub fn total_ink_percent(&self) -> f64 {
        (self.c + self.m + self.y + self.k) * 100.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorSwatch {
    pub name: &'static str,
    pub color: Rgba,
}

/// Starter palette for right-hand dockable swatch strip (LMB = fill, RMB = stroke).
pub const DEFAULT_PALETTE: &[ColorSwatch] = &[
    ColorSwatch { name: "Чёрный", color: Rgba::new(24, 28, 36, 255) },
    ColorSwatch { name: "Белый", color: Rgba::new(255, 255, 255, 255) },
    ColorSwatch { name: "Серый", color: Rgba::new(148, 154, 168, 255) },
    ColorSwatch { name: "Бирюзовый", color: Rgba::new(0, 194, 209, 255) },
    ColorSwatch { name: "Синий", color: Rgba::new(59, 130, 246, 255) },
    ColorSwatch { name: "Коралл", color: Rgba::new(242, 108, 108, 255) },
    ColorSwatch { name: "Оранжевый", color: Rgba::new(251, 146, 60, 255) },
    ColorSwatch { name: "Жёлтый", color: Rgba::new(250, 204, 21, 255) },
    ColorSwatch { name: "Зелёный", color: Rgba::new(52, 211, 153, 255) },
    ColorSwatch { name: "Фиолетовый", color: Rgba::new(167, 139, 250, 255) },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_and_white_cmyk() {
        let black = Cmyk::from_rgba(Rgba::new(0, 0, 0, 255));
        assert!((black.k - 1.0).abs() < 1e-6);
        let white = Cmyk::from_rgba(Rgba::new(255, 255, 255, 255));
        assert!(white.total_ink_percent() < 1e-6);
    }
}
