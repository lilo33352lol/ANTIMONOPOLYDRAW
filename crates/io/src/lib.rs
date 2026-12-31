//! Stage 8: IO & Prepress
//! - Clean SVG exporter (`export_svg`)
//! - Prepress Preflight checker (`preflight_check`)
//! - Format list for future `.vfg` (zstd + postcard), PDF/X, DXF/PLT, and `libcdr`

use vf_core::{Document, FillStyle, NodeKind, Rgba};

pub fn supported_import_formats() -> &'static [&'static str] {
    &["vfg", "svg", "pdf", "dxf", "png", "jpg", "webp"]
}

fn hex_color(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

/// Export the active page of `doc` to clean, minimal SVG in millimeters.
pub fn export_svg(doc: &Document) -> String {
    let page = doc.current_page();
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.3}mm\" height=\"{:.3}mm\" viewBox=\"0 0 {:.3} {:.3}\">\n",
        page.width_mm, page.height_mm, page.width_mm, page.height_mm
    ));

    for layer in &page.layers {
        if !layer.visible {
            continue;
        }
        svg.push_str(&format!("  <g id=\"{}\">\n", layer.name));
        for node in &layer.nodes {
            if !node.visible {
                continue;
            }
            let fill = match node.fill {
                FillStyle::Solid(c) => hex_color(c),
                FillStyle::None => "none".to_string(),
            };
            let (stroke, stroke_w) = match node.stroke {
                Some(s) => (
                    hex_color(s.color),
                    if s.hairline { 0.1 } else { s.width_mm },
                ),
                None => ("none".to_string(), 0.0),
            };

            match &node.kind {
                NodeKind::Rect { x, y, w, h, radius_mm } => {
                    svg.push_str(&format!(
                        "    <rect x=\"{x:.3}\" y=\"{y:.3}\" width=\"{w:.3}\" height=\"{h:.3}\" rx=\"{radius_mm:.3}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_w:.3}\" />\n"
                    ));
                }
                NodeKind::Ellipse { cx, cy, rx, ry } => {
                    svg.push_str(&format!(
                        "    <ellipse cx=\"{cx:.3}\" cy=\"{cy:.3}\" rx=\"{rx:.3}\" ry=\"{ry:.3}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_w:.3}\" />\n"
                    ));
                }
                NodeKind::Line { x0, y0, x1, y1 } => {
                    svg.push_str(&format!(
                        "    <line x1=\"{x0:.3}\" y1=\"{y0:.3}\" x2=\"{x1:.3}\" y2=\"{y1:.3}\" stroke=\"{stroke}\" stroke-width=\"{stroke_w:.3}\" />\n"
                    ));
                }
                NodeKind::Polyline { points, closed } => {
                    let pts: Vec<String> = points.iter().map(|(x, y)| format!("{x:.3},{y:.3}")).collect();
                    let tag = if *closed { "polygon" } else { "polyline" };
                    svg.push_str(&format!(
                        "    <{tag} points=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_w:.3}\" />\n",
                        pts.join(" ")
                    ));
                }
                NodeKind::Text {
                    x,
                    y,
                    content,
                    font_size_pt,
                    font_family,
                } => {
                    let font_mm = font_size_pt * 25.4 / 72.0;
                    svg.push_str(&format!(
                        "    <text x=\"{x:.3}\" y=\"{y:.3}\" font-family=\"{font_family}\" font-size=\"{font_mm:.3}\" fill=\"{fill}\">{content}</text>\n"
                    ));
                }
            }
        }
        svg.push_str("  </g>\n");
    }

    svg.push_str("</svg>\n");
    svg
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightWarning {
    pub code: &'static str,
    pub message: String,
}

/// Basic prepress preflight check for print/plotter readiness.
pub fn preflight_check(doc: &Document) -> Vec<PreflightWarning> {
    let mut warnings = Vec::new();
    let page = doc.current_page();

    if page.bleed_mm < 2.0 {
        warnings.push(PreflightWarning {
            code: "BLEED_LOW",
            message: format!("Вылеты (bleed) {:.1} мм — для типографии рекомендуется ≥ 3 мм", page.bleed_mm),
        });
    }

    let mut total_nodes = 0usize;
    for layer in &page.layers {
        total_nodes += layer.nodes.len();
        for node in &layer.nodes {
            if let Some(stroke) = node.stroke {
                if stroke.hairline {
                    warnings.push(PreflightWarning {
                        code: "HAIRLINE",
                        message: format!("Объект '{}' имеет Hairline-обводку (подходит для плоттера, не для офсета)", node.name),
                    });
                }
            }
        }
    }

    if total_nodes == 0 {
        warnings.push(PreflightWarning {
            code: "EMPTY_PAGE",
            message: "На текущей странице нет объектов".to_string(),
        });
    }

    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use vf_core::SceneNode;

    #[test]
    fn exports_clean_svg_with_rect() {
        let mut doc = Document::default();
        let id = doc.alloc_id();
        doc.add_node(SceneNode::rect(id, 10.0, 20.0, 50.0, 30.0));

        let svg = export_svg(&doc);
        assert!(svg.contains("<svg "));
        assert!(svg.contains("width=\"210.000mm\""));
        assert!(svg.contains("<rect x=\"10.000\" y=\"20.000\""));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn preflight_detects_empty_and_hairline() {
        let mut doc = Document::default();
        let w = preflight_check(&doc);
        assert!(w.iter().any(|x| x.code == "EMPTY_PAGE"));

        let id = doc.alloc_id();
        let mut node = SceneNode::rect(id, 0.0, 0.0, 20.0, 20.0);
        if let Some(s) = node.stroke.as_mut() {
            s.hairline = true;
        }
        doc.add_node(node);
        let w2 = preflight_check(&doc);
        assert!(w2.iter().any(|x| x.code == "HAIRLINE"));
    }
}
