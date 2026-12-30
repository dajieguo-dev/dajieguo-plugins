//! 离线启动一次临时内核，核对实际安装顺序，不连接模型。
use djg_community_plugins::with_community;
use djg_plugins::{AppPaths, boot_with_plugins, default_plugins};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let plugins = with_community(default_plugins())?;
    let app = boot_with_plugins(AppPaths::at(dir.path().into()), tokio::runtime::Handle::current(), plugins)?;
    for id in app.harness.plugins() {
        println!("{id}");
    }
    app.harness.shutdown();
    Ok(())
}
