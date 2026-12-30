use std::sync::Arc;

use djg_core::{PromptContext, PromptSection};
use djg_plugins::AppPlugin;

const ID: &str = "community.evidence";

struct Evidence;

impl PromptSection for Evidence {
    fn id(&self) -> &str {
        ID
    }

    fn order(&self) -> i32 {
        25
    }

    fn render(&self, _: &PromptContext<'_>) -> Option<String> {
        Some("Report what you verified and identify any checks you could not run.".into())
    }
}

pub fn plugin() -> AppPlugin {
    AppPlugin::new(ID, |mut builder, _| {
        builder.section(Arc::new(Evidence));
        Ok(builder)
    })
    .requires(&["prompts"])
}
