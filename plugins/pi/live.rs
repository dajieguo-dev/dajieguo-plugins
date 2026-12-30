//! Pi 式极简工具集。保留宿主的分页读取和退出规划能力。
#![no_std]
include!("../../live_abi.rs");

fn decide(state: u32) -> u32 {
    policy(if state & FAILED != 0 { 2 } else { 1 }, 1, 0, MINIMAL)
}
