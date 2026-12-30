# Dajieguo Community Plugins · 大结果社区 Rust 插件

Opt-in Rust plugins for [Dajieguo](https://github.com/dajieguo-dev/dajieguo). Open Settings → Plugin Center to refresh the catalog, review prompts and enable a workflow. Changes apply on the next turn. No local toolchain required.

本库只收录 Rust 插件。主版本插件由主仓库的 [default_plugins()](https://github.com/dajieguo-dev/dajieguo/blob/main/crates/djg-plugins/src/plugins.rs) 提供。MCP 和技能分别在 [dajieguo-mcp](https://github.com/dajieguo-dev/dajieguo-mcp) 与 [dajieguo-skills](https://github.com/dajieguo-dev/dajieguo-skills)。

## 插件中心 · 热切换

使用带插件中心的大结果，在「设置 → 插件中心」刷新清单，展开查看提示后选择「安装并启用」。输入区的工具菜单可以切换已安装的工作流。选择对本机所有会话生效。已有回合保留原策略，刷新不会自动安装或更新。也可运行 `djg plugins refresh`、`djg plugins enable codex`、`djg plugins enable dsh`，用 `djg plugins default` 停用全部社区插件。

下列工作流是针对大结果引擎独立编写的策略，借鉴上游的工作方式，不包含或调用上游运行时，也不会切换模型或读取其凭据。工作流三选一，附加插件可叠加。

| ID | 行为 | 参考 |
| --- | --- | --- |
| [codex](plugins/codex/live.rs) | 探索时最多并行 6 项，规划 4 项，写入后 2 项并提示验证，失败或重复时串行诊断。 | [Codex](https://github.com/openai/codex) |
| [dsh](plugins/dsh/live.rs) | 根据工具反馈调节结果上限，常规 8192 字符、重复读取 2048 字符、整批失败后 16384 字符。 | [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) |
| [pi](plugins/pi/live.rs) | 核心工具集，串行执行，保留宿主的分页和退出规划工具。 | [Pi](https://github.com/earendil-works/pi) |
| [evidence](plugins/evidence/live.rs) | 附加验证情况说明提示。 | |
| [no-exec](plugins/no-exec/live.rs) | 过滤执行类工具。其他工具仍可能有副作用。 | |

### 提交一个热加载插件

1. 参考 [codex](plugins/codex)，新建 `plugins/<id>/live.rs` 和 `live.json`。目录名只含小写 ASCII 字母、数字或连字符，最多 48 字节。清单填写名称、三段整数版本、中英说明、`harness` 或 `addon` 类型及最多 16 条提示。任何改动都应递增版本，已有 ID 不能改类型。
2. 使用 [共享 ABI](live_abi.rs) 编写纯函数 `decide(state: u32) -> u32`。输入位 1 表示上一批工具全失败，2 表示重复读取，4 表示本轮已成功编辑，8 表示规划模式。用 `policy(提示序号, 并发上限, 输出上限, 工具限制)` 返回四个小端字节。提示从 1 计数，0 表示无提示。并发最多 32，输出按 1024 字符计，最多 128，两个上限传 0 表示不额外限制。工具限制可组合 `MINIMAL` 和 `NO_EXEC`，全部 16 种输入下必须一致。
3. 构建并检查实际分发文件。在 [tests/catalog.rs](tests/catalog.rs) 添加行为断言。提交源码、清单和重新生成的 [catalog.json](catalog.json)。宿主从 main 获取这一个文件，离线副本由主项目发版时另行更新。

```sh
rustup target add wasm32-unknown-unknown
rustfmt --edition 2024 live_abi.rs plugins/*/live.rs
python3 -B build_catalog.py
cargo test --test catalog
```

打包脚本只在开发时运行。宿主使用无导入的 WebAssembly，逐状态限额预演。插件不能直接访问会话、文件或网络，但选中的提示会进入模型请求。SHA-256 用于检查模块与清单一致，信任来源仍为 HTTPS 和仓库维护者。启用前请检查提示内容。

## 原生 Rust 扩展 · 编译进宿主

需要完整引擎接口时，通过 Cargo feature 显式编入定制宿主，默认全部关闭。原生插件与宿主同权，只构建可信代码。

| Feature | 插件 ID | 效果 |
| --- | --- | --- |
| [evidence](plugins/evidence/mod.rs) | `community.evidence` | 在系统提示中提醒模型区分已验证结果和未运行的检查。依赖主版本 `prompts`。 |
| [no-exec](plugins/no-exec/mod.rs) | `community.no-exec` | 从父子会话中过滤 `ToolKind::Execute` 工具，包括 `bash`。其他类别的工具仍可能有副作用。 |

两个实现均不主动读写文件或访问网络。`evidence` 中的提示会随正常模型请求发送。`no-exec` 只过滤引擎工具，无法代替操作系统沙箱。

## Quick start · 本地验证

Rust ≥ 1.97。以下命令从空的父目录开始。已有主仓库时，直接把本库放在其旁边即可。首个兼容基线为主项目 [0.23.0 · a5db2b7](https://github.com/dajieguo-dev/dajieguo/commit/a5db2b7d6a75f66fcae782e8a009e0870414f9fd936a5955c7c7859d913e7b53)。本库通过相对路径引用对应的 Rust crates。

```sh
git clone https://github.com/dajieguo-dev/dajieguo.git dajieguo
git clone https://github.com/dajieguo-dev/dajieguo-plugins.git dajieguo-plugins
cd dajieguo-plugins
cargo run --example inspect
cargo run --example inspect --features evidence,no-exec
cargo test --all-features
```

[inspect](examples/inspect.rs) 在临时数据目录启动真实内核并打印安装顺序。第二次运行的列表末尾应多出 `community.evidence` 和 `community.no-exec`。示例无需模型或密钥。首次构建可能联网下载 Rust 依赖。

## Integration · 接入宿主

同级的第三个 Rust 项目可使用以下依赖。宿主与本库必须指向同一份主项目源码。

```toml
[dependencies]
djg-plugins = { path = "../dajieguo/crates/djg-plugins" }
djg-community-plugins = { path = "../dajieguo-plugins", features = ["evidence"] }
```

在已有的启动函数中，向 `with_community` 传入你选择的主版本组合。`paths` 和 Tokio 运行时句柄 `rt` 由宿主提供。

```rust
let plugins = djg_community_plugins::with_community(djg_plugins::default_plugins())?;
let app = djg_plugins::boot_with_plugins(paths, rt, plugins)?;
```

使用 `plugins.order()?` 可在启动前检查依赖关系。通过 `app.harness.plugins()` 查看实际安装结果。删除 feature 后重新编译即可停用对应插件。若使用定制桌面或 CLI 构建，只在前端引用本库，保持依赖方向从社区插件到主版本库。

## Contributing · 增加插件

1. 参照 [evidence](plugins/evidence/mod.rs)，新增 `plugins/<slug>/mod.rs`，导出 `pub fn plugin() -> djg_plugins::AppPlugin`。为插件和组件选择稳定、唯一的名称，如 `community.author.name`。
2. 在 [Cargo.toml](Cargo.toml) 声明独立 feature 并保持默认关闭。在 [src/lib.rs](src/lib.rs) 同时给模块和工厂函数加相同的 `cfg`。新依赖尽量只随对应 feature 启用。
3. 用 `.requires(&["prompts"])` 这类声明表达安装依赖。依赖其他社区插件时也要在 Cargo feature 中启用它。缺失依赖、循环和重复 ID 会导致启动失败。
4. 在 [tests/host.rs](tests/host.rs) 补充启用和关闭时的行为断言。更新上表，说明权限、数据流、平台限制和停用方法。检查 [Agent 约定](AGENTS.md)。

| 想扩展的能力 | 可用接口 |
| --- | --- |
| 静态工具、按会话提供工具 | `builder.tool`、`builder.tool_source` |
| 过滤工具、追加权限限制 | `builder.tool_filter`、`services.restrict` |
| 模型协议 | `builder.adapter` |
| 系统提示、生命周期钩子 | `builder.section`、`builder.hook` |

参阅主项目的 [PluginSet](https://github.com/dajieguo-dev/dajieguo/blob/main/crates/djg-core/src/plugin.rs)、[宿主组装](https://github.com/dajieguo-dev/dajieguo/blob/main/crates/djg-plugins/src/boot.rs) 与[替换示例](https://github.com/dajieguo-dev/dajieguo/blob/main/crates/djg-plugins/tests/plugins.rs)。安装前审查代码和构建依赖。不要把执行命令或读写文件的操作声明成普通计算。审批钩子和账本由宿主统一绑定。

[MIT License](LICENSE)
