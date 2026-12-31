use kurbo::Rect;
use serde::{Deserialize, Serialize};

use crate::scene::{Layer, NodeId, SceneNode};
use crate::units::Unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PageOrientation {
    #[default]
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub bleed_mm: f64,
    pub orientation: PageOrientation,
    pub layers: Vec<Layer>,
}

impl Page {
    pub fn a4(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            width_mm: 210.0,
            height_mm: 297.0,
            bleed_mm: 3.0,
            orientation: PageOrientation::Portrait,
            layers: vec![Layer::default()],
        }
    }

    pub fn preset_a4_landscape(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            width_mm: 297.0,
            height_mm: 210.0,
            bleed_mm: 3.0,
            orientation: PageOrientation::Landscape,
            layers: vec![Layer::default()],
        }
    }

    pub fn preset_instagram_square(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            width_mm: 210.0,
            height_mm: 210.0,
            bleed_mm: 0.0,
            orientation: PageOrientation::Portrait,
            layers: vec![Layer::default()],
        }
    }

    pub fn toggle_orientation(&mut self) {
        std::mem::swap(&mut self.width_mm, &mut self.height_mm);
        self.orientation = match self.orientation {
            PageOrientation::Portrait => PageOrientation::Landscape,
            PageOrientation::Landscape => PageOrientation::Portrait,
        };
    }

    /// Page bounding rectangle in document world coordinates (mm).
    pub fn rect_mm(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width_mm, self.height_mm)
    }

    /// Bleed bounding rectangle around the page (mm).
    pub fn bleed_rect_mm(&self) -> Rect {
        self.rect_mm().inflate(self.bleed_mm, self.bleed_mm)
    }

    pub fn active_layer_mut(&mut self) -> &mut Layer {
        if self.layers.is_empty() {
            self.layers.push(Layer::default());
        }
        &mut self.layers[0]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridConfig {
    pub visible: bool,
    pub show_bleed: bool,
    pub show_rulers: bool,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            visible: true,
            show_bleed: true,
            show_rulers: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub title: String,
    pub unit: Unit,
    pub pages: Vec<Page>,
    pub active_page: usize,
    pub grid: GridConfig,
    /// Arrow-key nudge distance in mm.
    pub nudge_mm: f64,
    /// Ctrl+D duplicate offset in mm (CorelDRAW style).
    pub duplicate_offset_mm: (f64, f64),
    next_node_id: NodeId,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            title: "Untitled 1".to_string(),
            unit: Unit::Mm,
            pages: vec![Page::a4("Page 1")],
            active_page: 0,
            grid: GridConfig::default(),
            nudge_mm: 1.0,
            duplicate_offset_mm: (5.0, 5.0),
            next_node_id: 1,
        }
    }
}

impl Document {
    pub fn alloc_id(&mut self) -> NodeId {
        let id = self.next_node_id;
        self.next_node_id += 1;
        id
    }

    pub fn add_node(&mut self, node: SceneNode) {
        self.current_page_mut().active_layer_mut().nodes.push(node);
    }

    pub fn current_page(&self) -> &Page {
        &self.pages[self.active_page.min(self.pages.len() - 1)]
    }

    pub fn current_page_mut(&mut self) -> &mut Page {
        let idx = self.active_page.min(self.pages.len() - 1);
        &mut self.pages[idx]
    }

    pub fn add_page(&mut self) {
        let num = self.pages.len() + 1;
        let template = self.current_page();
        self.pages.push(Page {
            name: format!("Page {num}"),
            width_mm: template.width_mm,
            height_mm: template.height_mm,
            bleed_mm: template.bleed_mm,
            orientation: template.orientation,
            layers: vec![Layer::default()],
        });
        self.active_page = self.pages.len() - 1;
    }
}
