//! Writes the api's OpenAPI spec to the file given by `--out` (never through shell
//! redirection, which writes UTF-16 in PowerShell; AGENTS.md).
//! Usage: `cargo run -p api --bin openapi -- --out packages/api-contract/openapi.json`

use std::{fs, path::PathBuf, process::ExitCode};

use utoipa::OpenApi;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut out: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = args.next().map(PathBuf::from),
            other => {
                eprintln!("unknown argument: {other}\nusage: openapi --out <file>");
                return ExitCode::from(2);
            }
        }
    }
    let Some(out) = out else {
        eprintln!("usage: openapi --out <file>");
        return ExitCode::from(2);
    };

    let json = match api::ApiDoc::openapi().to_pretty_json() {
        Ok(j) => j,
        Err(e) => {
            eprintln!("could not serialise the spec: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty())
        && let Err(e) = fs::create_dir_all(dir)
    {
        eprintln!("could not create {}: {e}", dir.display());
        return ExitCode::FAILURE;
    }
    // LF line endings and a final newline, so the file is identical on every OS.
    if let Err(e) = fs::write(&out, format!("{}\n", json.replace("\r\n", "\n"))) {
        eprintln!("could not write {}: {e}", out.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {}", out.display());
    ExitCode::SUCCESS
}
