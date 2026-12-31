//! Шаблон плагина (Ctrl+C -> Ctrl+V).
//!
//! Как добавить свой плагин за 10 секунд:
//! 1. Скопируй этот файл в `crates/plugins/src/my_plugin.rs`.
//! 2. Переименуй `TemplatePlugin` -> `MyPlugin`.
//! 3. Поменяй `id`, `name`, `description`, `category` и логику внутри `run`.
//! 4. В `crates/plugins/src/lib.rs` добавь:
//!    ```ignore
//!    pub mod my_plugin;
//!    // внутри register_builtin_plugins:
//!    registry.register(my_plugin::MyPlugin::default());
//!    ```

use crate::plugin::{PluginCategory, PluginContext, PluginOutput, VectorPlugin};

#[derive(Default)]
pub struct TemplatePlugin;

impl VectorPlugin for TemplatePlugin {
    fn id(&self) -> &'static str {
        "vf.template.page_info"
    }

    fn name(&self) -> &'static str {
        "Инфо о странице"
    }

    fn description(&self) -> &'static str {
        "Показывает размер текущей страницы в мм (пример плагина)"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Utility
    }

    fn run(&mut self, ctx: &mut PluginContext<'_>) -> Result<PluginOutput, String> {
        let page = ctx.document.current_page();
        Ok(PluginOutput::Message(format!(
            "{}: {:.0} × {:.0} мм (вылеты {:.1} мм)",
            page.name, page.width_mm, page.height_mm, page.bleed_mm
        )))
    }
}

/// Ещё один простой пример: мгновенный поворот страницы на 90°.
#[derive(Default)]
pub struct RotatePagePlugin;

impl VectorPlugin for RotatePagePlugin {
    fn id(&self) -> &'static str {
        "vf.utility.rotate_page"
    }

    fn name(&self) -> &'static str {
        "Повернуть страницу"
    }

    fn description(&self) -> &'static str {
        "Меняет местами ширину и высоту текущей страницы"
    }

    fn category(&self) -> PluginCategory {
        PluginCategory::Utility
    }

    fn run(&mut self, ctx: &mut PluginContext<'_>) -> Result<PluginOutput, String> {
        ctx.document.current_page_mut().toggle_orientation();
        let page = ctx.document.current_page();
        Ok(PluginOutput::Message(format!(
            "Страница повёрнута: {:.0} × {:.0} мм",
            page.width_mm, page.height_mm
        )))
    }
}
