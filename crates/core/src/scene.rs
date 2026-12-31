use kurbo::{Point, Rect};
use serde::{Deserialize, Serialize};

pub type NodeId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const ACCENT_CYAN: Self = Self::new(0, 194, 209, 255);
    pub const INK_DARK: Self = Self::new(24, 28, 36, 255);
    pub const CORAL: Self = Self::new(242, 108, 108, 255);
    pub const WHITE: Self = Self::new(255, 255, 255, 255);
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FillStyle {
    None,
    Solid(Rgba),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub color: Rgba,
    /// Width in millimeters (ignored when `hairline` is true).
    pub width_mm: f64,
    pub hairline: bool,
    pub behind_fill: bool,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self {
            color: Rgba::INK_DARK,
            width_mm: 0.5,
            hairline: false,
            behind_fill: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeKind {
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radius_mm: f64,
    },
    Ellipse {
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
    },
    Line {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
    },
    Polyline {
        points: Vec<(f64, f64)>,
        closed: bool,
    },
    Text {
        x: f64,
        y: f64,
        content: String,
        font_size_pt: f64,
        font_family: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneNode {
    pub id: NodeId,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub fill: FillStyle,
    pub stroke: Option<StrokeStyle>,
    pub kind: NodeKind,
}

impl SceneNode {
    pub fn rect(id: NodeId, x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            id,
            name: format!("Прямоугольник {id}"),
            visible: true,
            locked: false,
            fill: FillStyle::Solid(Rgba::ACCENT_CYAN),
            stroke: Some(StrokeStyle::default()),
            kind: NodeKind::Rect {
                x,
                y,
                w,
                h,
                radius_mm: 0.0,
            },
        }
    }

    pub fn ellipse(id: NodeId, cx: f64, cy: f64, rx: f64, ry: f64) -> Self {
        Self {
            id,
            name: format!("Эллипс {id}"),
            visible: true,
            locked: false,
            fill: FillStyle::Solid(Rgba::CORAL),
            stroke: Some(StrokeStyle::default()),
            kind: NodeKind::Ellipse { cx, cy, rx, ry },
        }
    }

    pub fn text(id: NodeId, x: f64, y: f64, content: impl Into<String>) -> Self {
        Self {
            id,
            name: format!("Текст {id}"),
            visible: true,
            locked: false,
            fill: FillStyle::Solid(Rgba::INK_DARK),
            stroke: None,
            kind: NodeKind::Text {
                x,
                y,
                content: content.into(),
                font_size_pt: 28.0,
                font_family: "Default".to_string(),
            },
        }
    }

    pub fn bounds_mm(&self) -> Rect {
        match &self.kind {
            NodeKind::Rect { x, y, w, h, .. } => Rect::new(*x, *y, x + w, y + h),
            NodeKind::Ellipse { cx, cy, rx, ry } => Rect::new(cx - rx, cy - ry, cx + rx, cy + ry),
            NodeKind::Line { x0, y0, x1, y1 } => {
                Rect::from_points(Point::new(*x0, *y0), Point::new(*x1, *y1))
            }
            NodeKind::Polyline { points, .. } => {
                let Some(&(fx, fy)) = points.first() else {
                    return Rect::ZERO;
                };
                let mut min_x = fx;
                let mut max_x = fx;
                let mut min_y = fy;
                let mut max_y = fy;
                for &(px, py) in points.iter().skip(1) {
                    min_x = min_x.min(px);
                    max_x = max_x.max(px);
                    min_y = min_y.min(py);
                    max_y = max_y.max(py);
                }
                Rect::new(min_x, min_y, max_x, max_y)
            }
            NodeKind::Text {
                x,
                y,
                content,
                font_size_pt,
                ..
            } => {
                let h_mm = (font_size_pt * 25.4 / 72.0).max(4.0);
                let char_count = content.chars().count().max(1) as f64;
                let w_mm = (char_count * h_mm * 0.58).max(10.0);
                Rect::new(*x, *y, x + w_mm, y + h_mm * 1.2)
            }
        }
    }

    pub fn translate(&mut self, dx_mm: f64, dy_mm: f64) {
        match &mut self.kind {
            NodeKind::Rect { x, y, .. } => {
                *x += dx_mm;
                *y += dy_mm;
            }
            NodeKind::Ellipse { cx, cy, .. } => {
                *cx += dx_mm;
                *cy += dy_mm;
            }
            NodeKind::Line { x0, y0, x1, y1 } => {
                *x0 += dx_mm;
                *y0 += dy_mm;
                *x1 += dx_mm;
                *y1 += dy_mm;
            }
            NodeKind::Polyline { points, .. } => {
                for (px, py) in points.iter_mut() {
                    *px += dx_mm;
                    *py += dy_mm;
                }
            }
            NodeKind::Text { x, y, .. } => {
                *x += dx_mm;
                *y += dy_mm;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub printable: bool,
    pub nodes: Vec<SceneNode>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            name: "Слой 1".to_string(),
            visible: true,
            locked: false,
            printable: true,
            nodes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_bounds_and_translate() {
        let mut node = SceneNode::rect(1, 10.0, 20.0, 50.0, 30.0);
        let b = node.bounds_mm();
        assert_eq!((b.x0, b.y0, b.x1, b.y1), (10.0, 20.0, 60.0, 50.0));

        node.translate(5.0, -10.0);
        let b2 = node.bounds_mm();
        assert_eq!((b2.x0, b2.y0, b2.x1, b2.y1), (15.0, 10.0, 65.0, 40.0));
    }

    #[test]
    fn ellipse_bounds() {
        let node = SceneNode::ellipse(2, 100.0, 100.0, 25.0, 15.0);
        let b = node.bounds_mm();
        assert_eq!((b.x0, b.y0, b.x1, b.y1), (75.0, 85.0, 125.0, 115.0));
    }
}
