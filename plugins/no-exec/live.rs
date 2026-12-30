//! 限制执行类工具。
#![no_std]
include!("../../live_abi.rs");

fn decide(_: u32) -> u32 {
    policy(0, 0, 0, NO_EXEC)
}
