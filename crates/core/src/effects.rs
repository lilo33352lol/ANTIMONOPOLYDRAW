use serde::{Deserialize, Serialize};

/// Non-destructive Live Effects metadata (Stage 9).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LiveEffect {
    DropShadow {
        offset_x_mm: f64,
        offset_y_mm: f64,
        blur_mm: f64,
        opacity: f32,
    },
    Contour {
        steps: u32,
        offset_mm: f64,
    },
    Blend {
        steps: u32,
    },
}

/// Simple shelf-packing Auto-Nesting for plotter/laser sheets (Stage 9 Killer Feature).
/// Places rectangles `(w_mm, h_mm)` into a sheet of `sheet_w_mm` with `gap_mm` spacing.
/// Returns `(x_mm, y_mm)` positions in sheet coordinates.
pub fn auto_nest_rects(
    items: &[(f64, f64)],
    sheet_w_mm: f64,
    gap_mm: f64,
) -> Vec<(f64, f64)> {
    let mut positions = Vec::with_capacity(items.len());
    let mut cursor_x = gap_mm;
    let mut cursor_y = gap_mm;
    let mut shelf_h = 0.0_f64;

    for &(w, h) in items {
        if cursor_x + w + gap_mm > sheet_w_mm && cursor_x > gap_mm {
            cursor_x = gap_mm;
            cursor_y += shelf_h + gap_mm;
            shelf_h = 0.0;
        }
        positions.push((cursor_x, cursor_y));
        cursor_x += w + gap_mm;
        shelf_h = shelf_h.max(h);
    }

    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_nest_wraps_to_next_shelf() {
        let items = [(60.0, 20.0), (60.0, 30.0), (60.0, 15.0)];
        let placed = auto_nest_rects(&items, 140.0, 5.0);
        assert_eq!(placed.len(), 3);
        assert!((placed[0].1 - 5.0).abs() < 1e-9);
        assert!((placed[1].1 - 5.0).abs() < 1e-9);
        assert!(placed[2].1 > 30.0, "third item should wrap to next row");
    }
}
