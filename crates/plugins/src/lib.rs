pub mod plugin;
pub mod registry;
pub mod template;

pub use plugin::{PluginCategory, PluginContext, PluginOutput, VectorPlugin};
pub use registry::{PluginEntry, PluginRegistry};

/// Register built-in and copy-pasted (Ctrl+C / Ctrl+V) plugins here.
pub fn register_builtin_plugins(registry: &mut PluginRegistry) {
    registry.register(template::TemplatePlugin);
    registry.register(template::RotatePagePlugin);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vf_core::Document;

    #[test]
    fn register_and_run_builtin_plugins() {
        let mut registry = PluginRegistry::new();
        register_builtin_plugins(&mut registry);
        assert_eq!(registry.len(), 2);

        let mut doc = Document::default();
        let mut ctx = PluginContext {
            document: &mut doc,
            selected_count: 0,
        };

        let out = registry.run_by_id("vf.template.page_info", &mut ctx).unwrap();
        assert!(matches!(out, PluginOutput::Message(msg) if msg.contains("210 × 297")));

        let out = registry.run_by_id("vf.utility.rotate_page", &mut ctx).unwrap();
        assert!(matches!(out, PluginOutput::Message(msg) if msg.contains("297 × 210")));
        assert!((doc.current_page().width_mm - 297.0).abs() < 1e-9);
    }

    #[test]
    fn disabled_plugin_returns_error() {
        let mut registry = PluginRegistry::new();
        register_builtin_plugins(&mut registry);
        assert!(registry.set_enabled("vf.template.page_info", false));

        let mut doc = Document::default();
        let mut ctx = PluginContext {
            document: &mut doc,
            selected_count: 0,
        };
        assert!(registry.run_by_id("vf.template.page_info", &mut ctx).is_err());
    }
}
