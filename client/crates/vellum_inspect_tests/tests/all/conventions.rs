//! The conventions files, `data/client/conventions/<kind>.json`: how the client follows each
//! entry of `data/ui-conventions.json`, one file per section kind, for the parity list to count.

/// The section kinds of `data/ui-conventions.json` that have a conventions file.
const KINDS: [&str; 4] = ["exception", "settled", "no-equivalent", "not-seen"];

fn read(path: &str) -> serde_json::Value {
    let text = vellum_test_files::read_to_string(path)
        .unwrap_or_else(|why| panic!("{path} is not readable: {why}"));
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{path} is not JSON: {why}"))
}

/// Each conventions file's entries, by name, with the file's kind.
fn entries() -> Vec<(&'static str, String, serde_json::Value)> {
    KINDS
        .iter()
        .flat_map(|&kind| {
            let file = read(&format!("data/client/conventions/{kind}.json"));
            file["entries"]
                .as_object()
                .unwrap_or_else(|| panic!("conventions/{kind}.json has `entries`"))
                .iter()
                .map(|(name, entry)| (kind, name.clone(), entry.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A conventions file's key that names no entry of its section kind would count a convention
/// that does not exist, or one of another kind.
#[test]
fn every_key_names_an_entry_of_its_section() {
    let conventions = read("data/ui-conventions.json");
    let listed = conventions["entries"]
        .as_array()
        .expect("ui-conventions.json lists entries");
    for (kind, name, _) in entries() {
        assert!(
            listed
                .iter()
                .any(|e| e["kind"] == kind && e["name"].as_str() == Some(&name)),
            "conventions/{kind}.json: {name:?} is no `{kind}` entry of data/ui-conventions.json"
        );
    }
}
