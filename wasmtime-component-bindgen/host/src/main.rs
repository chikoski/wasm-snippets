use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;
use wasmtime::component::{Component, Linker};
use wasmtime::{Engine, Store};

wasmtime::component::bindgen!({
    path: "../wit",
    world: "guest",
});

use exports::example::grep::filter::{Line, LineList};

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    component: PathBuf,
    #[arg(long)]
    input: PathBuf,
}

struct GrepRunner {
    store: Store<()>,
    guest: Guest,
}

impl GrepRunner {
    fn new(component_path: &std::path::Path) -> wasmtime::Result<Self> {
        let engine = Engine::default();
        let component = Component::from_file(&engine, component_path)?;
        let linker = Linker::new(&engine);
        let mut store = Store::new(&engine, ());
        let guest = Guest::instantiate(&mut store, &component, &linker)?;
        Ok(Self { store, guest })
    }

    fn apply(&mut self, lines: &LineList) -> wasmtime::Result<Option<LineList>> {
        self.guest.example_grep_filter().call_apply(&mut self.store, lines)
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let content = std::fs::read_to_string(&cli.input)
        .with_context(|| format!("failed to read {}", cli.input.display()))?;
    let lines: LineList = content
        .lines()
        .enumerate()
        .map(|(i, text)| Line {
            number: (i + 1) as u32,
            content: text.to_string(),
        })
        .collect();

    let mut runner = GrepRunner::new(&cli.component)?;
    match runner.apply(&lines)? {
        Some(matched) => {
            for line in matched {
                println!("{}: {}", line.number, line.content);
            }
        }
        None => println!("no matching lines"),
    }
    Ok(())
}
