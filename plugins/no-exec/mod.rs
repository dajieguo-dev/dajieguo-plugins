//! 在所有会话中过滤执行类工具。只按工具声明的类别判断，不提供操作系统级隔离。
use std::sync::Arc;

use djg_core::tool::ToolFilter;
use djg_core::{SessionMeta, Tool, ToolKind};
use djg_plugins::AppPlugin;

struct NoExec;

impl ToolFilter for NoExec {
    fn allows(&self, tool: &dyn Tool, _: &SessionMeta) -> bool {
        tool.kind() != ToolKind::Execute
    }
}

pub fn plugin() -> AppPlugin {
    AppPlugin::new("community.no-exec", |mut builder, _| {
        builder.tool_filter(Arc::new(NoExec));
        Ok(builder)
    })
}
