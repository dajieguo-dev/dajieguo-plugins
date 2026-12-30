//! 按 Cargo feature 编译社区插件，交给宿主已有的插件组统一校验和安装。
use djg_core::Result;
use djg_plugins::{AppPlugin, AppPlugins};

#[cfg(feature = "evidence")]
#[path = "../plugins/evidence/mod.rs"]
mod evidence;
#[cfg(feature = "no-exec")]
#[path = "../plugins/no-exec/mod.rs"]
mod no_exec;

const PLUGINS: &[fn() -> AppPlugin] = &[
    #[cfg(feature = "evidence")]
    evidence::plugin,
    #[cfg(feature = "no-exec")]
    no_exec::plugin,
];

/// 只追加选中的插件。宿主仍可增删和替换，最终由 `order` 或 `boot_with_plugins` 检查依赖。
pub fn with_community(mut plugins: AppPlugins) -> Result<AppPlugins> {
    for create in PLUGINS {
        plugins.add(create())?;
    }
    Ok(plugins)
}
