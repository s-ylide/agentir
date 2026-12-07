//! The agentir command: prints the JSON Schema of a listed session, for consumers in other
//! languages to generate their types from, and reads a session registry directory into listed
//! sessions to check the adapters against the real thing.

use std::path::Path;
use std::process::ExitCode;

use agentir::attention::Entry;
use agentir::session_registry;

const USAGE: &str = "usage: agentir schema | agentir observe-registry <dir>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["schema"] => serde_json::to_string_pretty(&schemars::schema_for!(Entry)),
        ["observe-registry", dir] => match observe_registry(Path::new(dir)) {
            Ok(entries) => serde_json::to_string_pretty(&entries),
            Err(e) => {
                eprintln!("agentir: cannot read {dir}: {e}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    println!("{}", out.expect("agentir types serialize to JSON"));
    ExitCode::SUCCESS
}

/// Every `<pid>.json` entry in `dir` as a listed session, most urgent first, newest first within.
fn observe_registry(dir: &Path) -> std::io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for file in std::fs::read_dir(dir)? {
        let path = file?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let Ok(value) = serde_json::from_slice(&std::fs::read(&path)?) else {
            continue;
        };
        if let Some(session) = session_registry::session(&value) {
            entries.push(Entry::from(session));
        }
    }
    entries.sort_by(|a, b| {
        a.attention
            .cmp(&b.attention)
            .then(b.session.state.since.cmp(&a.session.state.since))
    });
    Ok(entries)
}
