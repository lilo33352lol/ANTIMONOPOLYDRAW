use vf_core::Document;

/// Category used to group plugins in the CapCut-style UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginCategory {
    Shape,
    Effect,
    Export,
    Tool,
    Utility,
}

impl PluginCategory {
    pub fn label(self) -> &'static str {
        match self {
            PluginCategory::Shape => "Фигуры",
            PluginCategory::Effect => "Эффекты",
            PluginCategory::Export => "Экспорт",
            PluginCategory::Tool => "Инструменты",
            PluginCategory::Utility => "Утилиты",
        }
    }
}

/// Safe context passed into a plugin when it runs.
pub struct PluginContext<'a> {
    pub document: &'a mut Document,
    pub selected_count: usize,
}

/// Result message or action returned by a plugin after execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginOutput {
    /// Short user-facing status toast shown in the bottom bar.
    Message(String),
    /// Plugin finished silently.
    None,
}

/// Minimal trait for copy-paste (Ctrl+C / Ctrl+V) Rust plugins in VectorForge.
///
/// To add your own plugin:
/// 1. Copy `src/template.rs` to a new file (e.g. `src/my_plugin.rs`).
/// 2. Rename the struct and fill in `id`, `name`, `description`, `category`, and `run`.
/// 3. Register one line in `src/lib.rs`: `registry.register(MyPlugin::default());`.
pub trait VectorPlugin: Send + Sync {
    /// Unique machine-readable id (e.g. `"vf.center_page"`).
    fn id(&self) -> &'static str;
    /// Short human-readable name shown in the UI.
    fn name(&self) -> &'static str;
    /// One-line description for beginners.
    fn description(&self) -> &'static str;
    /// UI category.
    fn category(&self) -> PluginCategory;
    /// Execute the plugin action.
    fn run(&mut self, ctx: &mut PluginContext<'_>) -> Result<PluginOutput, String>;
}
