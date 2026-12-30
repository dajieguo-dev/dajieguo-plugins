//! Codex 式工作流。探索阶段并行读取，遇到失败先逐项定位，写入成功后切到验证阶段。
#![no_std]
include!("../../live_abi.rs");

fn decide(state: u32) -> u32 {
    if state & PLAN != 0 {
        policy(1, 4, 0, 0)
    } else if state & (FAILED | REPEATED) != 0 {
        policy(2, 1, 0, 0)
    } else if state & EDITED != 0 {
        policy(3, 2, 0, 0)
    } else {
        policy(4, 6, 0, 0)
    }
}
