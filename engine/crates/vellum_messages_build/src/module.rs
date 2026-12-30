use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use crate::generate::{argument, param, parameters};
use crate::scan::{self, Constructor, constructors};
use crate::{entries, read_locale};

/// Read a module's words, check its translations against English, and generate its constructors.
pub fn module_source(id: &str, words: &Path) -> Result<String, String> {
    let english = words.join("en-US");
    if !english.is_dir() {
        return Err(format!(
            "{}: missing English fallback directory",
            english.display()
        ));
    }
    let fallback = read_constructors(&english)?;
    if fallback.is_empty() {
        return Err(format!(
            "{}: English fallback has no messages",
            english.display()
        ));
    }
    let by_key: BTreeMap<_, _> = fallback
        .iter()
        .map(|item| (item.key.as_str(), item))
        .collect();
    let mut source = rust(id, &fallback)?;
    source.push_str("\n/// The validated Fluent files for an exact locale.\npub fn files(locale: &str) -> &'static [(&'static str, &'static str)] {\n    match locale {\n");
    for folder in entries(words)?.into_iter().filter(|path| path.is_dir()) {
        let locale = folder
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("{}: invalid locale directory", folder.display()))?;
        let data = read_locale(&folder)?;
        if folder != english {
            for item in checked_constructors(&data.messages)? {
                validate_translation(&item, &by_key)?;
            }
        }
        writeln!(source, "        {locale:?} => &[").unwrap();
        for name in data.files {
            let path = folder.join(&name);
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            writeln!(source, "            ({name:?}, {text:?}),").unwrap();
        }
        source.push_str("        ],\n");
    }
    source.push_str("        _ => &[],\n    }\n}\n");
    Ok(source)
}

fn read_constructors(folder: &Path) -> Result<Vec<Constructor>, String> {
    checked_constructors(&read_locale(folder)?.messages)
}

fn checked_constructors(messages: &[scan::Message]) -> Result<Vec<Constructor>, String> {
    if let Some(message) = messages.iter().find(|message| !message.client.is_empty()) {
        return Err(format!(
            "{}: module messages take all variables as arguments. Remove # client from {}",
            message.location, message.id
        ));
    }
    constructors(messages)
}

fn validate_translation(
    item: &Constructor,
    fallback: &BTreeMap<&str, &Constructor>,
) -> Result<(), String> {
    let Some(english) = fallback.get(item.key.as_str()) else {
        return Err(format!(
            "{}: {} has no English fallback",
            item.location, item.key
        ));
    };
    for (name, numeric) in &item.params {
        match english.params.iter().find(|(arg, _)| arg == name) {
            None => {
                return Err(format!(
                    "{}: {} uses unknown variable ${name}. English at {} does not use it",
                    item.location, item.key, english.location
                ));
            }
            Some((_, false)) if *numeric => {
                return Err(format!(
                    "{}: {} selects on ${name}, which {} does not require to be numeric",
                    item.location, item.key, english.location
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

fn rust(id: &str, constructors: &[Constructor]) -> Result<String, String> {
    let mut out =
        String::from("// Generated from this module's English Fluent files. Do not edit.\n");
    let mut functions = BTreeMap::new();
    for item in constructors {
        let function = param(&item.key);
        if let Some(previous) = functions.insert(function.clone(), item) {
            return Err(format!(
                "{}: {} and {} would both generate {function}",
                item.location, item.key, previous.key
            ));
        }
        let mut args = BTreeSet::new();
        for (name, _) in &item.params {
            let arg = param(name);
            if !args.insert(arg.clone()) {
                return Err(format!(
                    "{}: multiple variables in {} would generate the parameter {arg}",
                    item.location, item.key
                ));
            }
        }
        let values: Vec<_> = item
            .params
            .iter()
            .map(|(name, numeric)| {
                format!(
                    "({name:?}, {})",
                    argument(name, *numeric, "message_api::Arg")
                )
            })
            .collect();
        writeln!(out, "\n/// The message `{}`.", item.key).unwrap();
        writeln!(out, "#[allow(clippy::too_many_arguments)]").unwrap();
        writeln!(
            out,
            "pub fn {function}({}) -> message_api::ModuleMessage {{",
            parameters(&item.params, "message_api::Arg")
        )
        .unwrap();
        writeln!(
            out,
            "    message_api::ModuleMessage {{ module: {id:?}, id: {:?}, args: vec![{}] }}\n}}",
            item.key,
            values.join(", ")
        )
        .unwrap();
    }
    Ok(out)
}
