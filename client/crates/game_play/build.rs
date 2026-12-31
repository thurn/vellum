//! Generates the sound names from the audio manifest and the mechanics' records.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    write_sounds(&manifest, &out_dir);
    write_events(&manifest, &out_dir);
}

/// Writes the events of `data/client/mechanics/`, the files by name and each file's events in
/// its order, as `sound::EVENTS` for `src/sound.rs` to include.
fn write_events(manifest: &Path, out_dir: &Path) {
    let directory = manifest.join("../../../data/client/mechanics");
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut paths: Vec<_> = fs::read_dir(&directory)
        .expect("the mechanics' records")
        .map(|entry| entry.expect("a record").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    let mut events = Vec::new();
    for path in paths {
        let text = fs::read_to_string(&path).unwrap();
        let record: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mechanic = record["name"].as_str().expect("a record's name");
        for event in record["events"].as_array().expect("a record's events") {
            let on = event["on"].as_str().expect("an event's `on`");
            events.push((mechanic.to_owned(), on.to_owned()));
        }
    }
    let mut out = format!(
        "/// The events of the mechanics' records: mechanic, event and the two joined.\npub const EVENTS: [(&str, &str, &str); {}] = [\n",
        events.len()
    );
    for (mechanic, on) in events {
        let joined = format!("{mechanic}/{on}");
        writeln!(out, "    ({mechanic:?}, {on:?}, {joined:?}),").unwrap();
    }
    out.push_str("];\n");
    fs::write(out_dir.join("events.rs"), out).unwrap();
}

/// Writes the names of the keys of `sounds` in `data/audio/manifest.json`, in the order the
/// file lists them, as `sound::NAMES` for `src/sound.rs` to include. `serde_json` keeps an
/// object's keys sorted, so the order is found from where each key stands in the file's text.
fn write_sounds(manifest: &Path, out_dir: &Path) {
    let path = manifest.join("../../../data/audio/manifest.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(&path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let sounds = json["sounds"]
        .as_object()
        .expect("the manifest's `sounds` is an object");
    let start = text
        .find("\"sounds\":")
        .expect("the manifest's text has `sounds`");
    let mut names: Vec<(usize, &String)> = sounds
        .keys()
        .map(|name| {
            let at = text[start..]
                .find(&format!("\"{name}\":"))
                .unwrap_or_else(|| panic!("the manifest's text has the sound {name}"));
            (at, name)
        })
        .collect();
    names.sort();
    let mut out = format!(
        "/// The sounds of `data/audio/manifest.json`, in the order the file lists them.\npub const NAMES: [&str; {}] = [\n",
        names.len()
    );
    for (_, name) in names {
        writeln!(out, "    {name:?},").unwrap();
    }
    out.push_str("];\n");
    fs::write(out_dir.join("sounds.rs"), out).unwrap();
}
