# 社区 Rust 插件贡献约定

- 本库只放 Rust 插件。主版本插件在相邻的 `../dajieguo`。MCP 服务和技能各自维护。
- 先读 [README](README.md)、[注册表](src/lib.rs) 与[宿主测试](tests/host.rs)。有主项目开发文档时参照 `../dajieguo/docs/plugin-development.md`。
- 热加载插件各用一个独立 ID，更新版本后运行 `python3 -B build_catalog.py` 并提交清单。原生插件一项能力对应一个可单独关闭的 feature。只通过公开接口注册，保持无 feature 时的默认行为。安装器不执行不可撤销操作，避免记录用户内容或密钥。
- 用临时目录与 `AppPaths::at` 测试。禁止读写真实数据目录或请求系统授权。注释、日志用中文，提交信息用英文。只提交自己的改动。
- 运行下列检查，并对新增 feature 单独执行 `cargo test --features <名称>`。报告未验证的平台和任何数据访问。

```sh
cargo fmt --all -- --check
cargo test --no-default-features
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```
