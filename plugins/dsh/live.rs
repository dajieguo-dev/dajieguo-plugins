//! DSH 式分步执行。缩短常规观察，重复查询时收紧预算，失败时保留更多诊断上下文。
#![no_std]
include!("../../live_abi.rs");

fn decide(state: u32) -> u32 {
    if state & FAILED != 0 {
        policy(1, 1, 16, 0)
    } else if state & REPEATED != 0 {
        policy(2, 1, 2, 0)
    } else {
        policy(3, 3, 8, 0)
    }
}
