//! yk-runtime: exécution WASM sandboxée (Wasmtime)

use anyhow::Result;
use wasmtime::{Engine, Linker, Module, Store, Instance, Config};

pub struct Runtime {
    engine: Engine,
}

pub struct WasmModule {
    module: Module,
}

impl Runtime {
    pub fn new() -> Self {
        let mut cfg = Config::default();
        cfg.wasm_multi_value(true);
        let engine = Engine::new(&cfg).expect("engine");
        Self { engine }
    }

    pub fn load_module(&self, bytes: &[u8]) -> Result<WasmModule> {
        let module = Module::from_binary(&self.engine, bytes)?;
        Ok(WasmModule { module })
    }

    pub fn instantiate(&self, m: &WasmModule) -> Result<Instance> {
        let linker = Linker::new(&self.engine);
        // No imports yet
        let mut store = Store::new(&self.engine, ());
        let instance = linker.instantiate(&mut store, &m.module)?;
        // Keep instance alive by returning it; note: callers likely need store as well in real usage
        Ok(instance)
    }
}
