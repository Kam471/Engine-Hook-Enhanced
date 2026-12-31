//! The list of pipelines a release brings (`pipelines.list`), made from the lists
//! of our own runs, and what one says.
//! How it is made before a release: `docs/building.md`.
//!
//! Run:
//! - `cargo run -p enginehook-d3d12 --example pipeline_list -- make <kind> <title> <out> <game data folder>...`
//! - `cargo run -p enginehook-d3d12 --example pipeline_list -- show <kind> <file>`
//!
//! `<kind>` is the kind of card the folders were prepared on, as the start line of
//! the log says it (`flavour=amd-ags`, `flavour=standard`); for `show`, the kind of card
//! that is to read the file: what a record means depends on it.
//! `<title>` is the BLAKE3 of the title's executable (64 hexadecimal digits), a
//! `<game data folder>` is `data` of the program or a copy: of it only the
//! device note, the pipeline logs and the marks of the finished preparations are read,
//! and nothing is written. No device is opened.

use std::path::Path;
use std::process::ExitCode;

use enginehook_d3d12::gpu_build;
use enginehook_d3d12::pipeline::{make_shipped_list, show_shipped_list};

/// Settles this process on the kind of card a file is made or read for.
fn settle(kind: &str) -> Result<(), String> {
    let card = gpu_build::named(kind).ok_or(format!("<kind>: {kind} is no kind of card"))?;
    gpu_build::settle(card);
    Ok(())
}

fn run(args: &[&str]) -> Result<String, String> {
    match args {
        ["make", kind, title, out, caches @ ..] if !caches.is_empty() => {
            settle(kind)?;
            let title = blake3::Hash::from_hex(title).map_err(|error| format!("<title>: {error}"))?;
            let caches: Vec<&Path> = caches.iter().map(Path::new).collect();
            let made = make_shipped_list(*title.as_bytes(), &caches).map_err(|refusal| refusal.to_string())?;
            std::fs::write(out, &made.file).map_err(|error| format!("{out}: {error}"))?;
            Ok(made.to_string())
        }
        ["show", kind, file] => {
            settle(kind)?;
            let bytes = std::fs::read(file).map_err(|error| format!("{file}: {error}"))?;
            show_shipped_list(&bytes).map_err(|refusal| refusal.to_string())
        }
        _ => Err("usage: pipeline_list make <kind> <title> <out> <game data folder>... | show <kind> <file>".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
