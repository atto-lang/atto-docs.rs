use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("Usage: atto-docs [--markdown]\nRender the pinned command registry as Markdown.");
        return ExitCode::SUCCESS;
    }
    if args.len() == 1 && (args[0] == "--version" || args[0] == "-V") {
        println!("atto-docs {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if !(args.is_empty() || (args.len() == 1 && args[0] == "--markdown")) {
        eprintln!("atto-docs: unsupported arguments");
        return ExitCode::from(2);
    }
    let document = match atto_docs::markdown(atto_help::REGISTRY) {
        Ok(value) => value,
        Err(message) => {
            eprintln!("atto-docs: {message}");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = io::stdout().lock().write_all(document.as_bytes()) {
        eprintln!("atto-docs: output failed: {error}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
