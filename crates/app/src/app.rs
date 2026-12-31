use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};
use kurbo::{Point as KPoint, Rect as KRect, Vec2 as KVec2};
use vf_core::{Camera, Document, FillStyle, NodeKind, Page, Rgba, SceneNode, UndoStack, Unit};
use vf_plugins::{register_builtin_plugins, PluginContext, PluginOutput, PluginRegistry};
use vf_render::generate_ticks;

use crate::theme::StudioTheme;

const RULER_SIZE: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTool {
    Pick,
    Shape,
    Pan,
    Zoom,
    Rectangle,
    Ellipse,
    Text,
}

impl ActiveTool {
    fn label(self) -> &'static str {
        match self {
            ActiveTool::Pick => "Выбор",
            ActiveTool::Shape => "Узлы",
            ActiveTool::Pan => "Рука",
            ActiveTool::Zoom => "Зум",
            ActiveTool::Rectangle => "Прямоуг.",
            ActiveTool::Ellipse => "Эллипс",
            ActiveTool::Text => "Текст",
        }
    }

    fn short_icon(self) -> &'static str {
        match self {
            ActiveTool::Pick => "V",
            ActiveTool::Shape => "N",
            ActiveTool::Pan => "H",
            ActiveTool::Zoom => "Z",
            ActiveTool::Rectangle => "R",
            ActiveTool::Ellipse => "E",
            ActiveTool::Text => "T",
        }
    }

    fn tooltip(self) -> &'static str {
        match self {
            ActiveTool::Pick => "Выбор и перемещение объектов (V) — будет в Этапе 3",
            ActiveTool::Shape => "Редактирование узлов и кривых (F10) — будет в Этапе 4",
            ActiveTool::Pan => "Двигать холст (H или средняя кнопка мыши)",
            ActiveTool::Zoom => "Приблизить / отдалить (клик ЛКМ / Alt+клик или колесо мыши)",
            ActiveTool::Rectangle => "Нарисовать прямоугольник (R) — будет в Этапе 2",
            ActiveTool::Ellipse => "Нарисовать эллипс (E) — будет в Этапе 2",
            ActiveTool::Text => "Добавить текст (T) — будет в Этапе 7",
        }
    }
}

pub struct VectorForgeApp {
    doc: Document,
    history: UndoStack<Document>,
    camera: Camera,
    plugins: PluginRegistry,
    active_tool: ActiveTool,
    selected_node_id: Option<u64>,
    imported_fonts: Vec<String>,
    font_path_input: String,
    cursor_world_mm: Option<KPoint>,
    drag_start_mm: Option<KPoint>,
    needs_initial_fit: bool,
    status_toast: Option<String>,
}

impl VectorForgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        StudioTheme::apply(&cc.egui_ctx);
        let mut plugins = PluginRegistry::new();
        register_builtin_plugins(&mut plugins);
        Self {
            doc: Document::default(),
            history: UndoStack::new(50),
            camera: Camera::default(),
            plugins,
            active_tool: ActiveTool::Pick,
            selected_node_id: None,
            imported_fonts: vec!["Default".to_string()],
            font_path_input: String::new(),
            cursor_world_mm: None,
            drag_start_mm: None,
            needs_initial_fit: true,
            status_toast: Some("Этап 2+: фигуры, живой текст, импорт шрифтов (.ttf/.otf) и плагины".into()),
        }
    }

    fn import_font_bytes(&mut self, ctx: &egui::Context, name: String, bytes: Vec<u8>) {
        let mut fonts = egui::FontDefinitions::default();
        // Keep previously imported fonts? Register this font as a named family.
        fonts
            .font_data
            .insert(name.clone(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        fonts
            .families
            .insert(egui::FontFamily::Name(name.clone().into()), vec![name.clone()]);
        ctx.set_fonts(fonts);
        if !self.imported_fonts.contains(&name) {
            self.imported_fonts.push(name.clone());
        }
        // Apply imported font immediately to currently selected text node, if any.
        if let Some(sel_id) = self.selected_node_id {
            for layer in &mut self.doc.current_page_mut().layers {
                for node in &mut layer.nodes {
                    if node.id == sel_id {
                        if let NodeKind::Text { font_family, .. } = &mut node.kind {
                            *font_family = name.clone();
                        }
                    }
                }
            }
        }
        self.status_toast = Some(format!("Шрифт импортирован: {name}"));
    }

    fn handle_dropped_fonts(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            let path = file.path.clone();
            if let Some(p) = path {
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if ext == "ttf" || ext == "otf" {
                    if let Ok(bytes) = std::fs::read(&p) {
                        let name = p
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("ImportedFont")
                            .to_string();
                        self.import_font_bytes(ctx, name, bytes);
                    }
                }
            }
        }
    }

    fn fit_page(&mut self, viewport_size: Vec2) {
        let page = self.doc.current_page();
        let rect = KRect::new(0.0, 0.0, page.width_mm, page.height_mm);
        let vp = KVec2::new(viewport_size.x as f64, viewport_size.y as f64);
        self.camera.fit_rect(rect, vp, 48.0);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, last_canvas_size: Vec2) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(egui::Key::F3) {
                let vp = KVec2::new(last_canvas_size.x as f64, last_canvas_size.y as f64);
                let center = KPoint::new(vp.x * 0.5, vp.y * 0.5);
                self.camera.zoom_at(0.5, center, vp);
            }
            if i.key_pressed(egui::Key::F4) {
                self.fit_page(last_canvas_size);
            }
            if i.key_pressed(egui::Key::H) {
                self.active_tool = ActiveTool::Pan;
            }
            if i.key_pressed(egui::Key::V) {
                self.active_tool = ActiveTool::Pick;
            }
            if i.key_pressed(egui::Key::Z) {
                self.active_tool = ActiveTool::Zoom;
            }
        });
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context, canvas_size: Vec2) {
        egui::TopBottomPanel::top("top_bar")
            .exact_height(50.0)
            .frame(
                egui::Frame::NONE
                    .fill(StudioTheme::BG_PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .stroke(Stroke::new(1.0, StudioTheme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Brand badge
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                    ui.painter().rect_filled(badge_rect, CornerRadius::same(8), StudioTheme::ACCENT);
                    ui.painter().text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        "VF",
                        FontId::proportional(14.0),
                        Color32::from_rgb(12, 20, 22),
                    );
                    ui.add_space(6.0);
                    ui.strong(egui::RichText::new("VectorForge").size(15.0).color(StudioTheme::TEXT_PRIMARY));
                    ui.label(egui::RichText::new("•").color(StudioTheme::TEXT_MUTED));
                    ui.label(egui::RichText::new(&self.doc.title).color(StudioTheme::TEXT_MUTED));

                    ui.add_space(20.0);
                    ui.separator();
                    ui.add_space(12.0);

                    // Quick view toggles (simple & obvious like CapCut)
                    ui.toggle_value(&mut self.doc.grid.visible, "Сетка");
                    ui.toggle_value(&mut self.doc.grid.show_rulers, "Линейки");
                    ui.toggle_value(&mut self.doc.grid.show_bleed, "Вылеты");

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(12.0);

                    // Zoom controls
                    if ui.button("−").on_hover_text("Отдалить (F3)").clicked() {
                        let vp = KVec2::new(canvas_size.x as f64, canvas_size.y as f64);
                        self.camera.zoom_at(0.8, KPoint::new(vp.x * 0.5, vp.y * 0.5), vp);
                    }
                    let zoom_text = format!("{:.0}%", self.camera.zoom_percent());
                    ui.label(egui::RichText::new(zoom_text).monospace().color(StudioTheme::TEXT_PRIMARY));
                    if ui.button("+").on_hover_text("Приблизить").clicked() {
                        let vp = KVec2::new(canvas_size.x as f64, canvas_size.y as f64);
                        self.camera.zoom_at(1.25, KPoint::new(vp.x * 0.5, vp.y * 0.5), vp);
                    }
                    if ui.button("Вписать (F4)").clicked() {
                        self.fit_page(canvas_size);
                    }

                    // Right-aligned Export button
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let export_btn = egui::Button::new(
                            egui::RichText::new("Экспорт").color(Color32::from_rgb(10, 20, 22)).strong(),
                        )
                        .fill(StudioTheme::ACCENT)
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(export_btn).on_hover_text("SVG / PDF / DXF / PNG — будет в Этапе 8").clicked() {
                            self.status_toast = Some("Экспорт будет добавлен на Этапе 8 (IO & Prepress)".into());
                        }
                    });
                });
            });
    }

    fn draw_left_toolbox(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("left_toolbox")
            .exact_width(68.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(StudioTheme::BG_PANEL)
                    .inner_margin(egui::Margin::symmetric(6, 10))
                    .stroke(Stroke::new(1.0, StudioTheme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let tools = [
                        ActiveTool::Pick,
                        ActiveTool::Shape,
                        ActiveTool::Rectangle,
                        ActiveTool::Ellipse,
                        ActiveTool::Text,
                        ActiveTool::Pan,
                        ActiveTool::Zoom,
                    ];

                    for tool in tools {
                        let selected = self.active_tool == tool;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(54.0, 50.0), Sense::click());
                        let bg = if selected {
                            StudioTheme::ACCENT_SOFT
                        } else if resp.hovered() {
                            StudioTheme::BG_CARD
                        } else {
                            Color32::TRANSPARENT
                        };
                        let border = if selected {
                            Stroke::new(1.5, StudioTheme::ACCENT)
                        } else {
                            Stroke::NONE
                        };
                        ui.painter().rect(rect, CornerRadius::same(10), bg, border, StrokeKind::Inside);

                        let fg = if selected {
                            StudioTheme::ACCENT
                        } else {
                            StudioTheme::TEXT_PRIMARY
                        };
                        ui.painter().text(
                            Pos2::new(rect.center().x, rect.top() + 19.0),
                            Align2::CENTER_CENTER,
                            tool.short_icon(),
                            FontId::proportional(15.0),
                            fg,
                        );
                        ui.painter().text(
                            Pos2::new(rect.center().x, rect.bottom() - 12.0),
                            Align2::CENTER_CENTER,
                            tool.label(),
                            FontId::proportional(10.0),
                            if selected { fg } else { StudioTheme::TEXT_MUTED },
                        );

                        if resp.on_hover_text(tool.tooltip()).clicked() {
                            self.active_tool = tool;
                        }
                        ui.add_space(4.0);
                    }
                });
            });
    }

    fn draw_right_inspector(&mut self, ctx: &egui::Context, canvas_size: Vec2) {
        egui::SidePanel::right("right_inspector")
            .exact_width(240.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(StudioTheme::BG_PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 12))
                    .stroke(Stroke::new(1.0, StudioTheme::BORDER)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Page settings card
                    card(ui, "Страница", |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Единицы:").color(StudioTheme::TEXT_MUTED));
                            egui::ComboBox::from_id_salt("doc_unit")
                                .selected_text(self.doc.unit.label())
                                .show_ui(ui, |ui| {
                                    for unit in Unit::ALL {
                                        ui.selectable_value(&mut self.doc.unit, unit, unit.label());
                                    }
                                });
                        });

                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Быстрые форматы:").color(StudioTheme::TEXT_MUTED).small());
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("A4").clicked() {
                                let name = self.doc.current_page().name.clone();
                                *self.doc.current_page_mut() = Page::a4(name);
                                self.fit_page(canvas_size);
                            }
                            if ui.button("A4 Альбом").clicked() {
                                let name = self.doc.current_page().name.clone();
                                *self.doc.current_page_mut() = Page::preset_a4_landscape(name);
                                self.fit_page(canvas_size);
                            }
                            if ui.button("Квадрат").clicked() {
                                let name = self.doc.current_page().name.clone();
                                *self.doc.current_page_mut() = Page::preset_instagram_square(name);
                                self.fit_page(canvas_size);
                            }
                        });

                        ui.add_space(6.0);
                        let unit = self.doc.unit;
                        let page = self.doc.current_page_mut();
                        let mut w = unit.from_mm(page.width_mm);
                        let mut h = unit.from_mm(page.height_mm);
                        let mut bleed = unit.from_mm(page.bleed_mm);

                        ui.horizontal(|ui| {
                            ui.label("Ш:");
                            if ui.add(egui::DragValue::new(&mut w).speed(1.0).suffix(format!(" {}", unit.label()))).changed() {
                                page.width_mm = unit.to_mm(w.max(1.0));
                            }
                            ui.label("В:");
                            if ui.add(egui::DragValue::new(&mut h).speed(1.0).suffix(format!(" {}", unit.label()))).changed() {
                                page.height_mm = unit.to_mm(h.max(1.0));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Вылеты (Bleed):");
                            if ui.add(egui::DragValue::new(&mut bleed).speed(0.5).range(0.0..=50.0).suffix(format!(" {}", unit.label()))).changed() {
                                page.bleed_mm = unit.to_mm(bleed.max(0.0));
                            }
                        });

                        if ui.button("Повернуть страницу").clicked() {
                            page.toggle_orientation();
                            self.fit_page(canvas_size);
                        }
                    });

                    ui.add_space(10.0);

                    // Beginner-friendly quick help card
                    card(ui, "Подсказки", |ui| {
                        let tips = [
                            ("Колесо мыши", "Зум к курсору"),
                            ("Средняя кнопка", "Двигать холст"),
                            ("F4", "Вписать страницу"),
                            ("F3", "Отдалить в 2 раза"),
                            ("H / V / Z", "Рука / Выбор / Зум"),
                        ];
                        for (key, desc) in tips {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(key).monospace().color(StudioTheme::ACCENT).small());
                                ui.label(egui::RichText::new(format!("— {desc}")).color(StudioTheme::TEXT_MUTED).small());
                            });
                        }
                    });

                    ui.add_space(10.0);

                    // Plugins card (Ctrl+C / Ctrl+V Rust plugins)
                    card(ui, "Плагины (Rust)", |ui| {
                        let mut run_id: Option<&'static str> = None;
                        for entry in self.plugins.entries_mut() {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut entry.enabled, "");
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(entry.plugin.name())
                                            .color(StudioTheme::TEXT_PRIMARY)
                                            .small(),
                                    );
                                    ui.label(
                                        egui::RichText::new(entry.plugin.category().label())
                                            .color(StudioTheme::TEXT_MUTED)
                                            .small(),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let btn = ui
                                        .add_enabled(entry.enabled, egui::Button::new("▶").small())
                                        .on_hover_text(entry.plugin.description());
                                    if btn.clicked() {
                                        run_id = Some(entry.plugin.id());
                                    }
                                });
                            });
                            ui.add_space(4.0);
                        }
                        if let Some(id) = run_id {
                            let mut ctx = PluginContext {
                                document: &mut self.doc,
                                selected_count: 0,
                            };
                            match self.plugins.run_by_id(id, &mut ctx) {
                                Ok(PluginOutput::Message(msg)) => self.status_toast = Some(msg),
                                Ok(PluginOutput::None) => {}
                                Err(err) => self.status_toast = Some(format!("Ошибка плагина: {err}")),
                            }
                        }
                    });

                    ui.add_space(10.0);

                    // Text & Fonts card (live text editing + .ttf/.otf font import)
                    card(ui, "Текст и шрифты", |ui| {
                        let mut load_font_path: Option<String> = None;

                        ui.label(
                            egui::RichText::new("Перетащите .ttf/.otf в окно или укажите путь:")
                                .color(StudioTheme::TEXT_MUTED)
                                .small(),
                        );
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.font_path_input)
                                    .desired_width(140.0)
                                    .hint_text("C:\\fonts\\font.ttf"),
                            );
                            if ui.small_button("Загрузить").clicked() && !self.font_path_input.trim().is_empty() {
                                load_font_path = Some(self.font_path_input.trim().to_string());
                            }
                        });

                        if let Some(path_str) = load_font_path {
                            let p = std::path::Path::new(&path_str);
                            match std::fs::read(p) {
                                Ok(bytes) => {
                                    let name = p
                                        .file_stem()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("ImportedFont")
                                        .to_string();
                                    self.import_font_bytes(ctx, name, bytes);
                                    self.font_path_input.clear();
                                }
                                Err(err) => {
                                    self.status_toast = Some(format!("Не удалось загрузить шрифт: {err}"));
                                }
                            }
                        }

                        ui.add_space(6.0);

                        if ui.button("+ Добавить текст на страницу").clicked() {
                            self.history.push(self.doc.clone());
                            let id = self.doc.alloc_id();
                            let page = self.doc.current_page();
                            let node = SceneNode::text(id, page.width_mm * 0.2, page.height_mm * 0.25, "Привет!");
                            self.doc.add_node(node);
                            self.selected_node_id = Some(id);
                            self.status_toast = Some("Текст добавлен — редактируйте справа".into());
                        }

                        if let Some(sel_id) = self.selected_node_id {
                            let mut found_text = false;
                            for layer in &mut self.doc.current_page_mut().layers {
                                for node in &mut layer.nodes {
                                    if node.id == sel_id {
                                        if let NodeKind::Text {
                                            content,
                                            font_size_pt,
                                            font_family,
                                            ..
                                        } = &mut node.kind
                                        {
                                            found_text = true;
                                            ui.add_space(6.0);
                                            ui.label(egui::RichText::new("Текст:").color(StudioTheme::TEXT_MUTED).small());
                                            ui.text_edit_singleline(content);
                                            ui.horizontal(|ui| {
                                                ui.label("Размер:");
                                                ui.add(
                                                    egui::DragValue::new(font_size_pt)
                                                        .speed(1.0)
                                                        .range(6.0..=300.0)
                                                        .suffix(" pt"),
                                                );
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label("Шрифт:");
                                                egui::ComboBox::from_id_salt("text_font_family")
                                                    .selected_text(font_family.as_str())
                                                    .show_ui(ui, |ui| {
                                                        for fam in &self.imported_fonts {
                                                            ui.selectable_value(font_family, fam.clone(), fam);
                                                        }
                                                    });
                                            });
                                        }
                                    }
                                }
                            }
                            if !found_text {
                                ui.label(
                                    egui::RichText::new("Выберите текстовый объект")
                                        .color(StudioTheme::TEXT_MUTED)
                                        .small(),
                                );
                            }
                        } else {
                            ui.label(
                                egui::RichText::new("Нажмите «+ Добавить текст» или кликните инструментом T на холсте")
                                    .color(StudioTheme::TEXT_MUTED)
                                    .small(),
                            );
                        }
                    });
                });
            });
    }

    fn draw_bottom_bar(&mut self, ctx: &egui::Context, canvas_size: Vec2) {
        egui::TopBottomPanel::bottom("bottom_bar")
            .exact_height(34.0)
            .frame(
                egui::Frame::NONE
                    .fill(StudioTheme::BG_PANEL)
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .stroke(Stroke::new(1.0, StudioTheme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Page tabs (CorelDRAW style)
                    let mut switch_to = None;
                    for (idx, page) in self.doc.pages.iter().enumerate() {
                        let active = idx == self.doc.active_page;
                        let resp = ui.selectable_label(active, &page.name);
                        if resp.clicked() {
                            switch_to = Some(idx);
                        }
                    }
                    if let Some(idx) = switch_to {
                        self.doc.active_page = idx;
                        self.fit_page(canvas_size);
                    }
                    if ui.small_button("+").on_hover_text("Добавить страницу").clicked() {
                        self.doc.add_page();
                        self.fit_page(canvas_size);
                    }

                    ui.separator();

                    // Live status info
                    let unit = self.doc.unit;
                    let dec = unit.decimals();
                    if let Some(pos) = self.cursor_world_mm {
                        let x = unit.from_mm(pos.x);
                        let y = unit.from_mm(pos.y);
                        ui.label(
                            egui::RichText::new(format!(
                                "X: {x:.dec$}  Y: {y:.dec$} {}",
                                unit.label()
                            ))
                            .monospace()
                            .small()
                            .color(StudioTheme::TEXT_PRIMARY),
                        );
                    } else {
                        ui.label(egui::RichText::new("X: —  Y: —").monospace().small().color(StudioTheme::TEXT_MUTED));
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{} • {:.0}%", self.active_tool.label(), self.camera.zoom_percent()))
                                .small()
                                .color(StudioTheme::TEXT_MUTED),
                        );
                        if let Some(msg) = &self.status_toast {
                            ui.label(egui::RichText::new(msg).small().color(StudioTheme::TEXT_MUTED));
                        }
                    });
                });
            });
    }

    fn draw_canvas(&mut self, ctx: &egui::Context) -> Vec2 {
        let mut out_canvas_size = Vec2::new(800.0, 600.0);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(StudioTheme::BG_CANVAS))
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                let show_rulers = self.doc.grid.show_rulers;
                let ruler_offset = if show_rulers { RULER_SIZE } else { 0.0 };

                let canvas_rect = Rect::from_min_max(
                    Pos2::new(full_rect.left() + ruler_offset, full_rect.top() + ruler_offset),
                    full_rect.max,
                );
                out_canvas_size = canvas_rect.size();

                if self.needs_initial_fit && canvas_rect.width() > 20.0 && canvas_rect.height() > 20.0 {
                    self.fit_page(canvas_rect.size());
                    self.needs_initial_fit = false;
                }

                let response = ui.allocate_rect(canvas_rect, Sense::click_and_drag());
                let vp_k = KVec2::new(canvas_rect.width() as f64, canvas_rect.height() as f64);

                // Track cursor in world mm
                if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                    if canvas_rect.contains(ptr) {
                        let local = KPoint::new((ptr.x - canvas_rect.left()) as f64, (ptr.y - canvas_rect.top()) as f64);
                        self.cursor_world_mm = Some(self.camera.screen_to_world(local, vp_k));
                    } else {
                        self.cursor_world_mm = None;
                    }
                }

                // Zoom to cursor with mouse wheel
                let scroll_y = ui.input(|i| i.raw_scroll_delta.y);
                if scroll_y.abs() > 0.0 && response.hovered() {
                    if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                        let local = KPoint::new((ptr.x - canvas_rect.left()) as f64, (ptr.y - canvas_rect.top()) as f64);
                        let factor = (1.12_f64).powf((scroll_y / 40.0) as f64);
                        self.camera.zoom_at(factor, local, vp_k);
                    }
                }

                // Pan via Middle Mouse, Hand tool, or Space + drag
                let space_held = ui.input(|i| i.key_down(egui::Key::Space));
                let middle_drag = ui.input(|i| i.pointer.middle_down());
                let primary_pan = response.dragged_by(egui::PointerButton::Primary)
                    && (self.active_tool == ActiveTool::Pan || space_held);
                if middle_drag || primary_pan {
                    let delta = ui.input(|i| i.pointer.delta());
                    self.camera.pan_by_screen_delta(KVec2::new(delta.x as f64, delta.y as f64));
                }

                // Click-to-zoom when Zoom tool is active
                if response.clicked() && self.active_tool == ActiveTool::Zoom {
                    if let Some(ptr) = response.interact_pointer_pos() {
                        let local = KPoint::new((ptr.x - canvas_rect.left()) as f64, (ptr.y - canvas_rect.top()) as f64);
                        let alt = ui.input(|i| i.modifiers.alt);
                        let factor = if alt { 0.5 } else { 1.5 };
                        self.camera.zoom_at(factor, local, vp_k);
                    }
                }

                // Drag-to-create Rectangle / Ellipse
                let is_draw_tool = matches!(self.active_tool, ActiveTool::Rectangle | ActiveTool::Ellipse);
                if is_draw_tool && response.drag_started_by(egui::PointerButton::Primary) {
                    self.drag_start_mm = self.cursor_world_mm;
                }
                if is_draw_tool && response.drag_stopped_by(egui::PointerButton::Primary) {
                    if let (Some(start), Some(end)) = (self.drag_start_mm.take(), self.cursor_world_mm) {
                        let x0 = start.x.min(end.x);
                        let y0 = start.y.min(end.y);
                        let w = (end.x - start.x).abs();
                        let h = (end.y - start.y).abs();
                        if w > 0.5 && h > 0.5 {
                            self.history.push(self.doc.clone());
                            let id = self.doc.alloc_id();
                            let node = match self.active_tool {
                                ActiveTool::Rectangle => SceneNode::rect(id, x0, y0, w, h),
                                ActiveTool::Ellipse => SceneNode::ellipse(id, x0 + w * 0.5, y0 + h * 0.5, w * 0.5, h * 0.5),
                                _ => unreachable!(),
                            };
                            let label = node.name.clone();
                            self.doc.add_node(node);
                            self.status_toast = Some(format!("Создан объект: {label}"));
                        }
                    }
                }

                let painter = ui.painter().with_clip_rect(canvas_rect);
                painter.rect_filled(canvas_rect, 0.0, StudioTheme::BG_CANVAS);

                // Adaptive grid on infinite pasteboard
                if self.doc.grid.visible {
                    self.draw_grid(&painter, canvas_rect, vp_k);
                }

                // Page shadow, page surface, border, and optional bleed frame
                self.draw_page(&painter, canvas_rect, vp_k);

                // Scene nodes (Stage 2)
                self.draw_scene(&painter, canvas_rect, vp_k);

                // Live preview while dragging a new shape
                if let (Some(start), Some(end)) = (self.drag_start_mm, self.cursor_world_mm) {
                    let s0 = self.camera.world_to_screen(start, vp_k);
                    let s1 = self.camera.world_to_screen(end, vp_k);
                    let preview = Rect::from_two_pos(
                        Pos2::new(s0.x as f32 + canvas_rect.left(), s0.y as f32 + canvas_rect.top()),
                        Pos2::new(s1.x as f32 + canvas_rect.left(), s1.y as f32 + canvas_rect.top()),
                    );
                    let stroke = Stroke::new(1.5, StudioTheme::ACCENT);
                    match self.active_tool {
                        ActiveTool::Rectangle => {
                            painter.rect_stroke(preview, 0.0, stroke, StrokeKind::Inside);
                        }
                        ActiveTool::Ellipse => {
                            painter.add(egui::Shape::ellipse_stroke(preview.center(), preview.size() * 0.5, stroke));
                        }
                        _ => {}
                    }
                }

                // Rulers
                if show_rulers {
                    self.draw_rulers(ui.painter(), full_rect, canvas_rect, vp_k);
                }
            });

        out_canvas_size
    }

    fn draw_scene(&self, painter: &Painter, canvas_rect: Rect, vp_k: KVec2) {
        let to_screen = |wx: f64, wy: f64| -> Pos2 {
            let p = self.camera.world_to_screen(KPoint::new(wx, wy), vp_k);
            Pos2::new(p.x as f32 + canvas_rect.left(), p.y as f32 + canvas_rect.top())
        };
        let to_c32 = |c: Rgba| Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a);

        for layer in &self.doc.current_page().layers {
            if !layer.visible {
                continue;
            }
            for node in &layer.nodes {
                if !node.visible {
                    continue;
                }
                let fill = match node.fill {
                    FillStyle::Solid(c) => to_c32(c),
                    FillStyle::None => Color32::TRANSPARENT,
                };
                let stroke = match node.stroke {
                    Some(s) => {
                        let w_px = if s.hairline {
                            1.0
                        } else {
                            (s.width_mm * self.camera.px_per_mm).max(0.5) as f32
                        };
                        Stroke::new(w_px, to_c32(s.color))
                    }
                    None => Stroke::NONE,
                };

                match &node.kind {
                    NodeKind::Rect { x, y, w, h, radius_mm } => {
                        let r = Rect::from_min_max(to_screen(*x, *y), to_screen(x + w, y + h));
                        let cr = (*radius_mm * self.camera.px_per_mm).max(0.0) as f32;
                        painter.rect(r, cr, fill, stroke, StrokeKind::Middle);
                    }
                    NodeKind::Ellipse { cx, cy, rx, ry } => {
                        let c = to_screen(*cx, *cy);
                        let radii = Vec2::new(
                            (*rx * self.camera.px_per_mm) as f32,
                            (*ry * self.camera.px_per_mm) as f32,
                        );
                        painter.add(egui::Shape::ellipse_filled(c, radii, fill));
                        if stroke.width > 0.0 {
                            painter.add(egui::Shape::ellipse_stroke(c, radii, stroke));
                        }
                    }
                    NodeKind::Line { x0, y0, x1, y1 } => {
                        painter.line_segment([to_screen(*x0, *y0), to_screen(*x1, *y1)], stroke);
                    }
                    NodeKind::Polyline { points, closed } => {
                        if points.len() >= 2 {
                            let mut pts: Vec<Pos2> = points.iter().map(|&(x, y)| to_screen(x, y)).collect();
                            if *closed {
                                pts.push(pts[0]);
                            }
                            painter.add(egui::Shape::line(pts, stroke));
                        }
                    }
                }
            }
        }
    }

    fn draw_grid(&self, painter: &Painter, canvas_rect: Rect, vp_k: KVec2) {
        let vis = self.camera.visible_world_rect(vp_k);
        let x_ticks = generate_ticks(vis.x0, vis.x1, self.camera.px_per_mm, self.doc.unit, 90.0);
        let y_ticks = generate_ticks(vis.y0, vis.y1, self.camera.px_per_mm, self.doc.unit, 90.0);

        for t in x_ticks {
            let sx = self.camera.world_to_screen(KPoint::new(t.world_mm, 0.0), vp_k).x as f32 + canvas_rect.left();
            let color = if t.is_major { StudioTheme::GRID_MAJOR } else { StudioTheme::GRID_MINOR };
            painter.line_segment([Pos2::new(sx, canvas_rect.top()), Pos2::new(sx, canvas_rect.bottom())], Stroke::new(1.0, color));
        }
        for t in y_ticks {
            let sy = self.camera.world_to_screen(KPoint::new(0.0, t.world_mm), vp_k).y as f32 + canvas_rect.top();
            let color = if t.is_major { StudioTheme::GRID_MAJOR } else { StudioTheme::GRID_MINOR };
            painter.line_segment([Pos2::new(canvas_rect.left(), sy), Pos2::new(canvas_rect.right(), sy)], Stroke::new(1.0, color));
        }
    }

    fn draw_page(&self, painter: &Painter, canvas_rect: Rect, vp_k: KVec2) {
        let page = self.doc.current_page();
        let p0 = self.camera.world_to_screen(KPoint::new(0.0, 0.0), vp_k);
        let p1 = self.camera.world_to_screen(KPoint::new(page.width_mm, page.height_mm), vp_k);
        let page_rect = Rect::from_min_max(
            Pos2::new(p0.x as f32 + canvas_rect.left(), p0.y as f32 + canvas_rect.top()),
            Pos2::new(p1.x as f32 + canvas_rect.left(), p1.y as f32 + canvas_rect.top()),
        );

        // Drop shadow
        let shadow_rect = page_rect.translate(Vec2::new(6.0, 8.0));
        painter.rect_filled(shadow_rect, 2.0, Color32::from_rgba_premultiplied(0, 0, 0, 110));

        // White paper
        painter.rect_filled(page_rect, 1.0, Color32::from_rgb(252, 252, 254));
        painter.rect_stroke(page_rect, 1.0, Stroke::new(1.0, Color32::from_rgb(90, 96, 112)), StrokeKind::Outside);

        // Bleed guide
        if self.doc.grid.show_bleed && page.bleed_mm > 0.0 {
            let b = page.bleed_rect_mm();
            let b0 = self.camera.world_to_screen(KPoint::new(b.x0, b.y0), vp_k);
            let b1 = self.camera.world_to_screen(KPoint::new(b.x1, b.y1), vp_k);
            let bleed_rect = Rect::from_min_max(
                Pos2::new(b0.x as f32 + canvas_rect.left(), b0.y as f32 + canvas_rect.top()),
                Pos2::new(b1.x as f32 + canvas_rect.left(), b1.y as f32 + canvas_rect.top()),
            );
            painter.rect_stroke(bleed_rect, 0.0, Stroke::new(1.0, StudioTheme::BLEED), StrokeKind::Outside);
        }

        // Subtle label above page
        painter.text(
            Pos2::new(page_rect.left(), page_rect.top() - 6.0),
            Align2::LEFT_BOTTOM,
            format!("{}  ({:.0} × {:.0} mm)", page.name, page.width_mm, page.height_mm),
            FontId::proportional(11.0),
            StudioTheme::TEXT_MUTED,
        );
    }

    fn draw_rulers(&self, painter: &Painter, full_rect: Rect, canvas_rect: Rect, vp_k: KVec2) {
        let corner = Rect::from_min_size(full_rect.min, Vec2::splat(RULER_SIZE));
        let top_ruler = Rect::from_min_max(
            Pos2::new(canvas_rect.left(), full_rect.top()),
            Pos2::new(full_rect.right(), canvas_rect.top()),
        );
        let left_ruler = Rect::from_min_max(
            Pos2::new(full_rect.left(), canvas_rect.top()),
            Pos2::new(canvas_rect.left(), full_rect.bottom()),
        );

        painter.rect_filled(corner, 0.0, StudioTheme::BG_RULER);
        painter.rect_filled(top_ruler, 0.0, StudioTheme::BG_RULER);
        painter.rect_filled(left_ruler, 0.0, StudioTheme::BG_RULER);
        painter.rect_stroke(top_ruler, 0.0, Stroke::new(1.0, StudioTheme::BORDER), StrokeKind::Inside);
        painter.rect_stroke(left_ruler, 0.0, Stroke::new(1.0, StudioTheme::BORDER), StrokeKind::Inside);
        painter.text(
            corner.center(),
            Align2::CENTER_CENTER,
            self.doc.unit.label(),
            FontId::proportional(9.5),
            StudioTheme::TEXT_MUTED,
        );

        let vis = self.camera.visible_world_rect(vp_k);

        // Horizontal ticks
        let top_p = painter.with_clip_rect(top_ruler);
        for t in generate_ticks(vis.x0, vis.x1, self.camera.px_per_mm, self.doc.unit, 80.0) {
            let sx = self.camera.world_to_screen(KPoint::new(t.world_mm, 0.0), vp_k).x as f32 + canvas_rect.left();
            let tick_h = if t.is_major { 11.0 } else { 5.0 };
            top_p.line_segment(
                [Pos2::new(sx, top_ruler.bottom() - tick_h), Pos2::new(sx, top_ruler.bottom())],
                Stroke::new(1.0, StudioTheme::TEXT_MUTED),
            );
            if t.is_major {
                top_p.text(
                    Pos2::new(sx + 3.0, top_ruler.top() + 3.0),
                    Align2::LEFT_TOP,
                    format_tick(t.value_in_unit),
                    FontId::proportional(9.5),
                    StudioTheme::TEXT_MUTED,
                );
            }
        }

        // Vertical ticks
        let left_p = painter.with_clip_rect(left_ruler);
        for t in generate_ticks(vis.y0, vis.y1, self.camera.px_per_mm, self.doc.unit, 80.0) {
            let sy = self.camera.world_to_screen(KPoint::new(0.0, t.world_mm), vp_k).y as f32 + canvas_rect.top();
            let tick_w = if t.is_major { 11.0 } else { 5.0 };
            left_p.line_segment(
                [Pos2::new(left_ruler.right() - tick_w, sy), Pos2::new(left_ruler.right(), sy)],
                Stroke::new(1.0, StudioTheme::TEXT_MUTED),
            );
            if t.is_major {
                left_p.text(
                    Pos2::new(left_ruler.left() + 2.0, sy + 2.0),
                    Align2::LEFT_TOP,
                    format_tick(t.value_in_unit),
                    FontId::proportional(9.0),
                    StudioTheme::TEXT_MUTED,
                );
            }
        }

        // Live cursor markers on rulers
        if let Some(pos) = self.cursor_world_mm {
            let screen = self.camera.world_to_screen(pos, vp_k);
            let cx = screen.x as f32 + canvas_rect.left();
            let cy = screen.y as f32 + canvas_rect.top();
            top_p.line_segment(
                [Pos2::new(cx, top_ruler.top()), Pos2::new(cx, top_ruler.bottom())],
                Stroke::new(1.5, StudioTheme::ACCENT),
            );
            left_p.line_segment(
                [Pos2::new(left_ruler.left(), cy), Pos2::new(left_ruler.right(), cy)],
                Stroke::new(1.5, StudioTheme::ACCENT),
            );
        }
    }
}

impl eframe::App for VectorForgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_fonts(ctx);
        let last_size = ctx.screen_rect().size();
        self.handle_shortcuts(ctx, last_size);
        self.draw_top_bar(ctx, last_size);
        self.draw_left_toolbox(ctx);
        self.draw_right_inspector(ctx, last_size);
        self.draw_bottom_bar(ctx, last_size);
        let _canvas_size = self.draw_canvas(ctx);
    }
}

fn card(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(StudioTheme::BG_CARD)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(10))
        .stroke(Stroke::new(1.0, StudioTheme::BORDER))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).strong().color(StudioTheme::TEXT_PRIMARY));
            ui.add_space(6.0);
            add_contents(ui);
        });
}

fn format_tick(val: f64) -> String {
    if (val - val.round()).abs() < 1e-6 {
        format!("{:.0}", val)
    } else {
        format!("{:.1}", val)
    }
}
