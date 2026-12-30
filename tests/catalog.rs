//! 独立验证实际分发的 Wasm，无需主端加载本地清单。
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimitsBuilder};

#[test]
fn 逐项校验分发包与各个状态的返回值() {
    let catalog: Value = serde_json::from_str(include_str!("../catalog.json")).unwrap();
    assert_eq!(catalog["schema"], 1);
    let mut seen = std::collections::BTreeSet::new();
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let linker = Linker::new(&engine);
    for package in catalog["plugins"].as_array().unwrap() {
        let id = package["id"].as_str().unwrap();
        assert!(seen.insert(id));
        let bytes = STANDARD.decode(package["wasm"].as_str().unwrap()).unwrap();
        assert_eq!(djg_core::sha256_hex(&bytes), package["sha256"]);
        let module = Module::new(&engine, &bytes[..]).unwrap();
        assert_eq!(module.imports().count(), 0);
        let mut restrictions = None;
        for state in 0..16 {
            let limits = StoreLimitsBuilder::new()
                .instances(1)
                .memories(1)
                .memory_size(131072)
                .tables(1)
                .table_elements(32)
                .trap_on_grow_failure(true)
                .build();
            let mut store = Store::new(&engine, limits);
            store.limiter(|limits| limits);
            store.set_fuel(10000).unwrap();
            let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
            let func = instance.get_typed_func::<i32, i32>(&store, "djg_v1").unwrap();
            let [prompt, parallel, output, flags] = func.call(&mut store, state).unwrap().to_le_bytes();
            assert!(usize::from(prompt) <= package["prompts"].as_array().unwrap().len());
            assert!(parallel <= 32 && output <= 128 && flags <= 3);
            assert_eq!(*restrictions.get_or_insert(flags), flags);
            match id {
                "codex" if state & 8 != 0 => assert_eq!(parallel, 4),
                "codex" if state & 3 != 0 => assert_eq!(parallel, 1),
                "codex" if state & 4 != 0 => assert_eq!(parallel, 2),
                "codex" => assert_eq!(parallel, 6),
                "dsh" if state & 1 != 0 => assert_eq!(output, 16),
                "dsh" if state & 2 != 0 => assert_eq!(output, 2),
                "dsh" => assert_eq!(output, 8),
                "pi" => assert_eq!((parallel, flags), (1, 1)),
                "evidence" => assert_eq!(prompt, 1),
                "no-exec" => assert_eq!(flags, 2),
                _ => {}
            }
        }
    }
    for id in ["codex", "dsh", "pi", "evidence", "no-exec"] {
        assert!(seen.contains(id));
    }
}
