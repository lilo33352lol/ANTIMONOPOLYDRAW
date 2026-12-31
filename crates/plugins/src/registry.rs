use crate::plugin::{PluginContext, PluginOutput, VectorPlugin};

pub struct PluginEntry {
    pub plugin: Box<dyn VectorPlugin>,
    pub enabled: bool,
}

/// In-memory registry of loaded Rust plugins.
#[derive(Default)]
pub struct PluginRegistry {
    entries: Vec<PluginEntry>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new plugin. If a plugin with the same `id` already exists, it is replaced.
    pub fn register<P: VectorPlugin + 'static>(&mut self, plugin: P) {
        let id = plugin.id();
        if let Some(existing) = self.entries.iter_mut().find(|e| e.plugin.id() == id) {
            existing.plugin = Box::new(plugin);
            existing.enabled = true;
            return;
        }
        self.entries.push(PluginEntry {
            plugin: Box::new(plugin),
            enabled: true,
        });
    }

    pub fn entries(&self) -> &[PluginEntry] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut [PluginEntry] {
        &mut self.entries
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.plugin.id() == id) {
            entry.enabled = enabled;
            return true;
        }
        false
    }

    pub fn run_by_id(&mut self, id: &str, ctx: &mut PluginContext<'_>) -> Result<PluginOutput, String> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.plugin.id() == id)
            .ok_or_else(|| format!("Плагин '{id}' не найден"))?;
        if !entry.enabled {
            return Err(format!("Плагин '{}' выключен", entry.plugin.name()));
        }
        entry.plugin.run(ctx)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
