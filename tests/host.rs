//! 只通过主项目公开接口验证安装结果、父子会话和权限边界。
use djg_community_plugins::with_community;
use djg_core::{ModelRef, PermissionMode, ToolMode};
use djg_plugins::{AppPaths, boot_with_plugins, default_plugins};

#[test]
fn 保留主版本插件顺序且只追加启用项() {
    let mut expected = default_plugins().order().unwrap();
    if cfg!(feature = "evidence") {
        expected.push("community.evidence");
    }
    if cfg!(feature = "no-exec") {
        expected.push("community.no-exec");
    }
    let plugins = with_community(default_plugins()).unwrap();
    assert_eq!(plugins.order().unwrap(), expected);
    assert_eq!(with_community(plugins).is_err(), cfg!(any(feature = "evidence", feature = "no-exec")));
}

#[cfg(feature = "evidence")]
#[test]
fn 移除提示插件后能在启动前发现缺失的依赖() {
    let mut plugins = default_plugins();
    plugins.remove("prompts").unwrap();
    let error = with_community(plugins).unwrap().order().unwrap_err().to_string();
    assert!(error.contains("community.evidence") && error.contains("prompts"));
}

#[tokio::test]
async fn 验证实际提示内容和父子会话可用工具() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = dir.path().join("project");
    std::fs::create_dir(&workspace).unwrap();
    let plugins = with_community(default_plugins()).unwrap();
    let order = plugins.order().unwrap();
    let paths = AppPaths::at(dir.path().join("data"));
    let app = boot_with_plugins(paths, tokio::runtime::Handle::current(), plugins).unwrap();
    let h = &app.harness;
    assert_eq!(h.plugins(), order);
    assert_eq!(h.hooks().iter().filter(|hook| hook.name() == "permission").count(), 1);
    let mut root = h.new_session(workspace).unwrap().meta();
    root.tool_mode = ToolMode::Full;
    root.permission_mode = PermissionMode::Ask;
    let prompt = h.prompt_breakdown(&root, &ModelRef::new("demo", "demo"));
    let section = prompt.section("community.evidence");
    assert_eq!(section.is_some(), cfg!(feature = "evidence"));
    if let Some(section) = section {
        assert!(section.text.contains("Report what you verified"));
    }
    let child = h.create_child_session(&root, "test", "child".into(), "general", PermissionMode::Ask).unwrap();
    let bash = h.tools().get("bash").unwrap();
    for meta in [&root, &child.meta()] {
        assert_eq!(h.tool_visible(bash.as_ref(), meta), !cfg!(feature = "no-exec"));
        let visible = h.visible_tools(meta);
        assert_eq!(visible.iter().any(|t| t.name() == "bash"), !cfg!(feature = "no-exec"));
        assert!(visible.iter().any(|t| t.name() == "read"));
    }
    root.tool_mode = ToolMode::Chat;
    assert!(h.visible_tools(&root).is_empty());
    h.shutdown();
}
