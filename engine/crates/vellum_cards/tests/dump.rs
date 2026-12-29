//! Compare the oracle dump's filters against the complete output for named cards.
//! Naming two cards keeps the test from generating witnesses for the whole pool.

use std::fs;
use std::process::Command;

use vellum_cards::names::{CUT_RIBBONS, FIRE_ICE, LIGHTNING_BOLT};

fn dump(named: [&str; 2], filters: Option<(&str, &str)>, offset: Option<usize>) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vellum_scenario"));
    command.args(["dump", "--generated", "2", "--seed", "17"]);
    for name in named {
        command.args(["--card", name]);
    }
    if let Some(start) = offset {
        command.args(["--page", &start.to_string(), "1"]);
    }
    let dir = std::env::temp_dir().join(format!("vellum-dump-{}", std::process::id()));
    if let Some((names, cards)) = filters {
        fs::create_dir_all(&dir).unwrap();
        for (flag, lines) in [("--names", names), ("--cards", cards)] {
            let path = dir.join(flag);
            fs::write(&path, lines).unwrap();
            command.arg(flag).arg(path);
        }
    }
    let out = command.output().unwrap();
    if filters.is_some() {
        fs::remove_dir_all(dir).unwrap();
    }
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn dump_stream(named: [&str; 2], filters: Option<(&str, &str)>, offset: usize) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vellum_scenario"));
    command.args(["dump", "--generated", "2", "--seed", "17"]);
    for name in named {
        command.args(["--card", name]);
    }
    command.args(["--pages", &offset.to_string(), "1"]);
    let dir = std::env::temp_dir().join(format!("vellum-dump-stream-{}", std::process::id()));
    if let Some((names, cards)) = filters {
        fs::create_dir_all(&dir).unwrap();
        for (flag, lines) in [("--names", names), ("--cards", cards)] {
            let path = dir.join(flag);
            fs::write(&path, lines).unwrap();
            command.arg(flag).arg(path);
        }
    }
    let out = command.output().unwrap();
    if filters.is_some() {
        fs::remove_dir_all(dir).unwrap();
    }
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn scoped_dump_preserves_witnesses_and_generated_seeds_in_order() {
    let full = dump([LIGHTNING_BOLT, CUT_RIBBONS], None, None);
    let split = format!("{LIGHTNING_BOLT} // Back");
    let (cut, _) = CUT_RIBBONS.split_once(" // ").unwrap();
    let (fire, _) = FIRE_ICE.split_once(" // ").unwrap();
    let cards = format!("Generated\n{split}\n{cut}\n{fire} // Other\n");
    let mut expected = Vec::new();
    let mut labels = Vec::new();
    let mut generated = false;
    let mut witness = false;
    for line in full.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap();
        let card = entry["card"].as_str().unwrap();
        let name = entry["name"].as_str().unwrap();
        let derived = name.starts_with("generated ");
        let keep = match card {
            "Generated" if !generated => {
                generated = true;
                true
            }
            LIGHTNING_BOLT if derived => {
                witness = true;
                true
            }
            // A front in `--cards` selects the full name, but in `--card` it
            // cannot request that full name's generated witnesses.
            CUT_RIBBONS => !derived,
            // Listing a different back in `--cards` excludes this card entirely.
            FIRE_ICE => false,
            _ => continue,
        };
        labels.push(format!("{card} / {name}"));
        if keep {
            expected.push(line);
        }
    }
    assert!(generated && witness);
    labels.reverse();
    labels.push(format!("{LIGHTNING_BOLT} / missing"));
    let labels = labels.join("\n");
    let filters = Some((labels.as_str(), cards.as_str()));
    let scoped = dump([&split, cut], filters, None);
    assert_eq!(scoped.lines().collect::<Vec<_>>(), expected);

    let mut pages = String::new();
    let mut expected_stream = String::new();
    for offset in 0..=cards.lines().count() {
        let output = dump([&split, cut], filters, Some(offset));
        expected_stream.push_str(&output);
        let (rows, trailer) = output.rsplit_once("# ").unwrap();
        pages.push_str(rows);
        let count = rows.lines().count();
        if trailer == format!("{count} false\n") {
            assert_eq!(pages, scoped);
            assert_eq!(dump_stream([&split, cut], filters, 0), expected_stream);
            assert_eq!(
                dump_stream([&split, cut], filters, offset + 1),
                "# 0 false\n"
            );
            return;
        }
        assert_eq!(trailer, format!("{count} true\n"));
    }
    panic!("the last dump page did not end the listing");
}

#[test]
fn checkpoints_read_the_face_cast_after_the_last_answer() {
    use serde_json::{Value, json};
    use vellum_cards::names::{BLAZE, CALLOUS_SELL_SWORD, FLEECEMANE_LION, GRIZZLY_BEARS};

    let cards = [BLAZE, CALLOUS_SELL_SWORD, FLEECEMANE_LION, GRIZZLY_BEARS];
    let path = std::env::temp_dir().join(format!("checkpoint-cards-{}", std::process::id()));
    fs::write(&path, cards.join("\n")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_vellum_scenario"));
    command.args(["dump", "--cards"]).arg(&path);
    for card in cards {
        command.args(["--card", card]);
    }
    let plain = command.output().unwrap();
    let checked = command.arg("--checkpoints").output().unwrap();
    fs::remove_file(path).unwrap();
    assert!(plain.status.success() && checked.status.success());
    let plain = String::from_utf8(plain.stdout).unwrap();
    assert!(!plain.contains("SpellState"));
    let mut seen = [false; 4];
    for line in String::from_utf8(checked.stdout).unwrap().lines() {
        let entry: Value = serde_json::from_str(line).unwrap();
        assert!(entry.get("failure").is_none(), "{}", entry["failure"]);
        let actions = entry["actions"].as_array().unwrap();
        let trace = entry["trace"].as_array().unwrap();
        assert_eq!(actions.len(), trace.len());
        for (i, action) in actions.iter().enumerate() {
            let fact = &action["assertion"];
            if fact["assert"] == "Monstrous" && fact["card"] == FLEECEMANE_LION {
                seen[3] |= fact["monstrous"] == true;
            }
            if fact["assert"] != "SpellState" || fact["depth"] != 0 {
                continue;
            }
            assert_eq!(trace[i]["kind"], "Priority");
            let state = &fact["state"];
            match trace[i]["stack"][0]["name"].as_str().unwrap() {
                "Burn Together" => {
                    assert_eq!(actions[i - 1]["kind"], "Target");
                    assert_eq!(state["colors"], json!(["Red"]));
                    assert_eq!(state["types"], json!(["SORCERY"]));
                    assert_eq!(state["mana_value"], 1);
                    assert!(state["pt"].is_null());
                    seen[0] = true;
                }
                BLAZE => {
                    assert_eq!(actions[i - 1]["kind"], "Target");
                    let x = actions[i - 2]["pick"]["n"].as_u64().unwrap();
                    assert_eq!(state["colors"], json!(["Red"]));
                    assert_eq!(state["types"], json!(["SORCERY"]));
                    assert_eq!(state["mana_value"], x + 1);
                    seen[1] |= x > 0;
                }
                GRIZZLY_BEARS => {
                    assert_eq!(actions[i - 1]["action"], "Cast");
                    assert_eq!(
                        state,
                        &json!({
                            "colors": ["Green"], "types": ["CREATURE"], "subtypes": ["Bear"],
                            "all_creature_types": false, "mana_value": 2, "pt": [2, 2]
                        })
                    );
                    seen[2] = true;
                }
                _ => {}
            }
        }
    }
    assert_eq!(seen, [true; 4]);
}
