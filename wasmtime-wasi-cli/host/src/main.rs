use std::path::PathBuf;

use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime::{Engine, Store};
use wasmtime_wasi::p2::bindings::Command;
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

struct HostState {
    ctx: WasiCtx,
    table: ResourceTable,
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.ctx,
            table: &mut self.table,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let component_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/wasm32-wasip2/debug/hello-wasi-cli.wasm"));

    run_async(&component_path).await?;
    Ok(())
}

async fn run_async(component_path: &std::path::Path) -> wasmtime::Result<()> {
    let engine = Engine::default();
    let mut linker = Linker::<HostState>::new(&engine);
    wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;

    let ctx = WasiCtxBuilder::new().inherit_stdio().build();
    let mut store = Store::new(
        &engine,
        HostState {
            ctx,
            table: ResourceTable::new(),
        },
    );

    let component = Component::from_file(&engine, component_path)?;
    let command = Command::instantiate_async(&mut store, &component, &linker).await?;
    let result = command.wasi_cli_run().call_run(&mut store).await?;

    if result.is_err() {
        return Err(wasmtime::Error::msg("wasi:cli/command returned error"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_sync_command() -> wasmtime::Result<()> {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let component_path = manifest_dir.join("../target/wasm32-wasip2/debug/hello-wasi-cli.wasm");

        let engine = Engine::default();
        let mut linker = Linker::<HostState>::new(&engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;

        let ctx = WasiCtxBuilder::new().inherit_stdio().build();
        let mut store = Store::new(
            &engine,
            HostState {
                ctx,
                table: ResourceTable::new(),
            },
        );

        let component = Component::from_file(&engine, &component_path)?;
        let command =
            wasmtime_wasi::p2::bindings::sync::Command::instantiate(&mut store, &component, &linker)?;
        let result = command.wasi_cli_run().call_run(&mut store)?;
        assert!(result.is_ok());
        Ok(())
    }
}
