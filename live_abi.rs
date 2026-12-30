// 所有插件共享的无导入入口。宿主穷举四个输入位并校验返回值。
pub const FAILED: u32 = 1;
pub const REPEATED: u32 = 2;
pub const EDITED: u32 = 4;
pub const PLAN: u32 = 8;
pub const MINIMAL: u8 = 1;
pub const NO_EXEC: u8 = 2;

pub const fn policy(prompt: u8, parallel: u8, output_kchars: u8, restrictions: u8) -> u32 {
    u32::from_le_bytes([prompt, parallel, output_kchars, restrictions])
}

// SAFETY: 每个独立模块只导出一次此符号，入参和返回值只包含单个 32 位整数。
#[unsafe(no_mangle)]
pub extern "C" fn djg_v1(state: u32) -> u32 {
    decide(state)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
