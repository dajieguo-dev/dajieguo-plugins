//! 额外提醒模型列出验证证据。
#![no_std]
include!("../../live_abi.rs");

fn decide(_: u32) -> u32 {
    policy(1, 0, 0, 0)
}
