//! The agentir command: prints the JSON Schema of a listed session, for consumers in other
//! languages to generate their types from, reads a session registry directory into listed
//! sessions to check the adapters against the real thing, and says whether what a program in
//! another language wrote is a [`Live`] session, field by field.

use std::path::Path;
use std::process::ExitCode;

use agentir::attention::Entry;
use agentir::live::Live;
use agentir::session_registry;
use serde_json::Value;

const USAGE: &str = "usage: agentir schema | agentir schema-live | agentir check-live (JSON array on stdin) | agentir observe-registry <dir>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["schema"] => serde_json::to_string_pretty(&schemars::schema_for!(Entry)),
        ["schema-live"] => serde_json::to_string_pretty(&schemars::schema_for!(Live)),
        ["check-live"] => match check_live() {
            Ok(n) => Ok(format!("{n} live sessions, each as agentir spells it")),
            Err(e) => {
                eprintln!("agentir: {e}");
                return ExitCode::FAILURE;
            }
        },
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

/// Reads live sessions from stdin and writes each back: what comes out different was not spelled
/// as [`Live`] spells it (a field it does not know, a name it does not use). A missing optional
/// field and a null one say the same.
fn check_live() -> Result<usize, String> {
    let given: Vec<Value> =
        serde_json::from_reader(std::io::stdin()).map_err(|e| format!("not a JSON array: {e}"))?;
    for (at, said) in given.iter().enumerate() {
        let live: Live = serde_json::from_value(said.clone()).map_err(|e| format!("[{at}]: {e}"))?;
        let mut back = serde_json::to_value(&live).map_err(|e| format!("[{at}]: {e}"))?;
        let mut said = said.clone();
        drop_nulls(&mut said);
        drop_nulls(&mut back);
        if said != back {
            return Err(format!("[{at}]: reads as\n{back}\nand was given as\n{said}"));
        }
    }
    Ok(given.len())
}

fn drop_nulls(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.retain(|_, v| !v.is_null());
            fields.values_mut().for_each(drop_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_nulls),
        _ => {}
    }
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
