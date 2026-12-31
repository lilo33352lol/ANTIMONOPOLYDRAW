use serde::{Deserialize, Serialize};

/// Type of a Bezier curve node (CorelDRAW Shape Tool F10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CurveNodeType {
    #[default]
    Cusp,
    Smooth,
    Symmetrical,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurveNode {
    pub x: f64,
    pub y: f64,
    pub handle_in: Option<(f64, f64)>,
    pub handle_out: Option<(f64, f64)>,
    pub node_type: CurveNodeType,
}

impl CurveNode {
    pub fn line(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            handle_in: None,
            handle_out: None,
            node_type: CurveNodeType::Cusp,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubPath {
    pub nodes: Vec<CurveNode>,
    pub closed: bool,
}

impl SubPath {
    /// Convert a parametric rectangle to editable curve nodes (Ctrl+Q).
    pub fn from_rect(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            nodes: vec![
                CurveNode::line(x, y),
                CurveNode::line(x + w, y),
                CurveNode::line(x + w, y + h),
                CurveNode::line(x, y + h),
            ],
            closed: true,
        }
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_converts_to_four_curve_nodes() {
        let path = SubPath::from_rect(10.0, 20.0, 100.0, 50.0);
        assert!(path.closed);
        assert_eq!(path.node_count(), 4);
    }
}
