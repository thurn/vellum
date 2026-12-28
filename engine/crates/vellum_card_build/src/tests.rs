use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

mod complete;
mod families;
mod relocate;
mod shortcuts;

use crate::complete::Group;
use crate::files::{card_files, set_crates};
use crate::generate::{REGISTRY_WATCH_DIRECTIVES, write_if_changed, write_out};
use crate::names::{camel, card_module, constant, constant_of_camel, set_module};
use crate::printed::{Subtypes, face_source, faces, shape_source};
use crate::store::Store;
use crate::{Printed, names_source, registry_source, set_crate_source, shared_source};

/// A record's line: the fields the reader needs, a card's first set and its faces' JSON.
fn record(kind: &str, name: &str, id: &str, first_set: Option<&str>, faces: &[&str]) -> String {
    let first = first_set.map_or(String::new(), |set| format!(",\"first_set\":\"{set}\""));
    let escaped = name.replace('"', "\\\"");
    format!(
        "{kind}:{name}\t{{\"name\":\"{escaped}\",\"oracle_id\":\"o\",\"scryfall_id\":\"{id}\",\
         \"set\":\"s\",\"collector_number\":\"1\"{first},\"layout\":\"{}\",\"faces\":[{}]}}\n",
        if kind == "token" { "token" } else { "normal" },
        faces.join(","),
    )
}

/// A face's JSON: its name, type line and the other fields given as JSON.
fn face(name: &str, type_line: &str, rest: &str) -> String {
    format!("{{\"name\":\"{name}\",\"type_line\":\"{type_line}\",\"side\":\"front\"{rest}}}")
}

#[test]
fn printed_defense_and_meld_links_are_read_from_the_store() {
    let face: vellum_card_store::Face =
        serde_json::from_str(&face("Test Battle", "Battle", ",\"defense\":\"5\"")).unwrap();
    let source = face_source(&face, 0, &subtypes()).unwrap();
    assert!(source.contains(".defense(5)"));

    let record: vellum_card_store::Record = serde_json::from_str(
        r#"{
            "name":"Test Meld", "oracle_id":"o", "scryfall_id":"c", "set":"s",
            "collector_number":"1", "layout":"meld",
            "meld":{"with":"Test Partner","into":"Test Result"}, "faces":[]
        }"#,
    )
    .unwrap();
    assert_eq!(
        shape_source(&record).as_deref(),
        Some(
            r#"vellum_card::definition::Shape::Meld { with: "Test Partner", into: "Test Result" }"#
        ),
    );
    // The combined back face is a record of its own that names no partner.
    let result: vellum_card_store::Record = serde_json::from_str(
        r#"{
            "name":"Test Result", "oracle_id":"o", "scryfall_id":"r", "set":"s",
            "collector_number":"1b", "layout":"meld", "faces":[]
        }"#,
    )
    .unwrap();
    assert_eq!(
        shape_source(&result).as_deref(),
        Some("vellum_card::definition::Shape::Melded"),
    );
}

/// The card store gives an omen card the layout of an adventurer card.
#[test]
fn an_adventure_layout_whose_inset_face_is_an_omen_is_an_omen_card() {
    for (subtype, shape) in [("Omen", "Omen"), ("Adventure", "Adventure")] {
        let front = face("Test Wyrm", "Creature — Dragon", "");
        let inset = face("Test Portent", &format!("Sorcery — {subtype}"), "");
        let record: vellum_card_store::Record = serde_json::from_str(&format!(
            r#"{{
                "name":"Test Wyrm // Test Portent", "oracle_id":"o", "scryfall_id":"c",
                "set":"s", "collector_number":"1", "layout":"adventure",
                "faces":[{front},{inset}]
            }}"#
        ))
        .unwrap();
        let written = format!("vellum_card::definition::Shape::{shape}");
        assert_eq!(shape_source(&record), Some(written));
    }
}

/// The store gives a prepare spell its creature's colors, but its own cost makes it red and green.
/// Another card that prepares the same spell then gives the same source, which one constant holds.
#[test]
fn a_prepare_spell_has_the_colors_of_its_own_cost() {
    let spell = |colors: &str| {
        let rest = format!(",\"mana_cost\":\"{{2}}{{R/G}}\",\"colors\":{colors}");
        let front = face("Test Crafter", "Artifact", "");
        let back = face("Test Tether", "Sorcery", &rest);
        let record: vellum_card_store::Record = serde_json::from_str(&format!(
            r#"{{
                "name":"Test Crafter // Test Tether", "oracle_id":"o", "scryfall_id":"c",
                "set":"s", "collector_number":"1", "layout":"prepare",
                "faces":[{front},{back}]
            }}"#
        ))
        .unwrap();
        faces(&record, &subtypes()).unwrap().remove(1).1
    };
    let green = spell(r#"["G"]"#);
    assert!(green.contains("RED") && green.contains("GREEN"), "{green}");
    assert_eq!(green, spell(r#"["G","R"]"#));
}

/// A split card whose type line has the subtype Room is a Room, and any other is a split card.
#[test]
fn a_split_layout_with_the_subtype_room_is_a_room() {
    for (line, shape) in [
        ("Enchantment — Room", "Room"),
        ("Instant", "Split { fuse: false }"),
    ] {
        let left = face("Test Hall", line, "");
        let right = face("Test Attic", line, "");
        let record: vellum_card_store::Record = serde_json::from_str(&format!(
            r#"{{
                "name":"Test Hall // Test Attic", "oracle_id":"o", "scryfall_id":"c",
                "set":"s", "collector_number":"1", "layout":"split",
                "faces":[{left},{right}]
            }}"#
        ))
        .unwrap();
        let written = format!("vellum_card::definition::Shape::{shape}");
        assert_eq!(shape_source(&record), Some(written));
    }
}

#[test]
fn a_prototype_line_becomes_the_faces_casting_option() {
    let text = ",\"mana_cost\":\"{7}\",\"power\":\"4\",\"toughness\":\"3\",\"oracle_text\":\
                \"Prototype {1}{U}{U} \u{2014} 2/1 (You may cast this spell with different mana \
                cost, color, and size.)\\nFlying\"";
    let face: vellum_card_store::Face =
        serde_json::from_str(&face("Test Proxy", "Artifact Creature", text)).unwrap();
    let source = face_source(&face, 0, &subtypes()).unwrap();
    assert!(
        source.contains(
            ".casting(&[vellum_card::CastingOption::prototype(vellum_card::mana(\"{1}{U}{U}\"), 2, 1)])"
        ),
        "{source}"
    );
    assert!(source.contains(".power_toughness(4, 3)"), "{source}");
}

/// The test store, its lines sorted as `just cards` writes them.
fn store_text() -> String {
    let human = |id, color| {
        let rest = format!(",\"colors\":[\"{color}\"],\"power\":\"1\",\"toughness\":\"1\"");
        record(
            "token",
            "Human Token",
            id,
            None,
            &[&face("Human Token", "Token Creature — Human", &rest)],
        )
    };
    // Two cards of one set that each make a Human Token, printed white and red.
    let maker = |name, id, token| {
        record(
            "card",
            name,
            id,
            Some("lea"),
            &[&face(name, "Sorcery", ",\"mana_cost\":\"{1}\"")],
        )
        .replace(
            "\"layout\"",
            &format!(
                "\"tokens\":[{{\"name\":\"Human Token\",\"scryfall_id\":\"{token}\"}}],\"layout\""
            ),
        )
    };
    let mut lines = [
        maker("Test Muster", "m", "h1"),
        maker("Test Rally", "r", "h2"),
        record(
            "card",
            "Fire // Ice",
            "x",
            Some("apc"),
            &[
                &face(
                    "Fire",
                    "Instant",
                    ",\"mana_cost\":\"{1}{R}\",\"colors\":[\"R\"]",
                ),
                &face(
                    "Ice",
                    "Instant",
                    ",\"mana_cost\":\"{1}{U}\",\"colors\":[\"U\"]",
                ),
            ],
        )
        .replace("\"layout\":\"normal\"", "\"layout\":\"split\""),
        "card:Henzie\t{\"alias\":\"Henzie \\\"Toolbox\\\" Torre\",\"scryfall_id\":\"y\"}\n".into(),
        record("card", "Henzie \"Toolbox\" Torre", "y", Some("snc"), &[]),
        "card:Ice\t{\"alias\":\"Fire // Ice\",\"scryfall_id\":\"x\"}\n".into(),
        record(
            "card",
            "Island",
            "i",
            Some("lea"),
            &[&face("Island", "Basic Land — Island", "")],
        ),
        record("card", "Lim-Dûl's Vault", "v", Some("all"), &[]),
        record(
            "card",
            "Plains",
            "p",
            Some("lea"),
            &[&face("Plains", "Basic Land — Plains", "")],
        ),
        human("h1", "W"),
        human("h2", "R"),
        record("token", "Island", "t", None, &[]),
    ];
    lines.sort();
    lines.concat()
}

/// The subtypes these tests' engine has.
fn subtypes() -> Subtypes {
    Subtypes::named(&["Plains", "Island", "Human", "Knight"])
}

/// `set_crate_source` of the crate at `dir` over the test store.
fn crate_source(dir: &Path, store: &Store) -> Result<String, String> {
    set_crate_source(
        dir,
        "../crate",
        &Group::NONE,
        &mut Printed::new(store, &subtypes()),
    )
}

/// A fresh directory under the system's temporary one, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("vellum_card_build-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn unchanged_card_output() {
    let scratch = Scratch::new("unchanged-card-output");
    let path = scratch.0.join("cards.rs");
    let original = b"const NUMBER: u8 = 1;\n";
    let changed = b"const NUMBER: u8 = 2;\n";

    write_if_changed(&path, original).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    let old = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(old)
        .unwrap();

    write_if_changed(&path, original).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), old);
    assert_eq!(fs::read(&path).unwrap(), original);

    assert_eq!(original.len(), changed.len());
    write_if_changed(&path, changed).unwrap();
    assert_eq!(fs::read(&path).unwrap(), changed);

    fs::remove_file(&path).unwrap();
    write_if_changed(&path, original).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn unchanged_card_output_surfaces_io_errors() {
    let scratch = Scratch::new("card-output-errors");
    assert!(write_if_changed(&scratch.0, b"source").is_err());
    let missing_parent = scratch.0.join("missing/cards.rs");
    assert_eq!(
        write_if_changed(&missing_parent, b"source")
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound,
    );
}

#[test]
#[should_panic(expected = "card generation failed")]
fn unchanged_card_output_surfaces_generation_errors() {
    write_out("cards.rs", Err("card generation failed".into()));
}

/// The same spellings `tools/tests/test_set_groups.py` holds Python's rules to.
#[test]
fn modules_and_constants_spell_names_plainly() {
    assert_eq!(set_module("m10"), "m10");
    assert_eq!(set_module("10e"), "set_10e");
    assert_eq!(set_module("mod"), "set_mod");
    assert_eq!(card_module("Lim-Dûl's Vault").unwrap(), "lim_duls_vault");
    assert_eq!(card_module("Fire // Ice").unwrap(), "fire_ice");
    assert_eq!(card_module("+2 Mace").unwrap(), "card_2_mace");
    assert_eq!(card_module("Static").unwrap(), "card_static");
    assert_eq!(
        constant("Jace, Vryn's Prodigy").unwrap(),
        "JACE_VRYNS_PRODIGY"
    );
    assert_eq!(constant("Life // Death").unwrap(), "LIFE_DEATH");
    assert_eq!(
        constant("Troll of Khazad-dûm").unwrap(),
        "TROLL_OF_KHAZAD_DUM"
    );
    assert!(card_module("Ætherize").is_err());
    assert!(card_module("!?").is_err());
}

#[test]
fn camel_case_constants_spell_names_and_back() {
    for (name, spelled, constant) in [
        (
            "Jace, Vryn's Prodigy",
            "JaceVrynsProdigy",
            "JACE_VRYNS_PRODIGY",
        ),
        ("Fire // Ice", "FireIce", "FIRE_ICE"),
        ("+2 Mace", "Card2Mace", "CARD_2_MACE"),
        (
            "Troll of Khazad-dûm",
            "TrollOfKhazadDum",
            "TROLL_OF_KHAZAD_DUM",
        ),
    ] {
        assert_eq!(camel(name).unwrap(), spelled);
        assert_eq!(constant_of_camel(spelled), constant);
    }
}

#[test]
fn the_store_finds_a_card_by_its_file_or_its_constant() {
    let store = Store::parse(&store_text()).unwrap();
    assert_eq!(store.in_set("lea", "island"), Ok("Island"));
    assert_eq!(store.in_set("apc", "fire_ice"), Ok("Fire // Ice"));
    // A face answers through its card's record.
    assert_eq!(store.in_set("apc", "ice"), Ok("Ice"));
    assert_eq!(store.in_set("snc", "henzie"), Ok("Henzie"));
    assert_eq!(store.by_constant("LIM_DULS_VAULT"), Ok("Lim-Dûl's Vault"));
    assert!(
        store
            .in_set("lea", "iland")
            .unwrap_err()
            .contains("no card")
    );
    let misplaced = store.in_set("apc", "island").unwrap_err();
    assert!(misplaced.contains("first printed in lea"), "{misplaced}");
    assert!(store.by_constant("ILAND").is_err());
}

/// A second card in a set costs one new file: nothing else lists it.
#[test]
fn a_new_file_is_listed_with_no_other_edit() {
    let scratch = Scratch::new("new-file");
    let store = Store::parse(&store_text()).unwrap();
    scratch.write("cards_1993/Cargo.toml", "");
    scratch.write("cards_1993/lib.rs", "");
    scratch.write(
        "cards_1993/lea/plains.rs",
        "names::PLAINS names::ISLAND names::*",
    );
    let dir = scratch.0.join("cards_1993");
    let modules = |dir: &Path| -> Vec<String> {
        card_files(dir)
            .into_iter()
            .map(|f| format!("{}::{}", f.set, f.module))
            .collect()
    };
    assert_eq!(modules(&dir), ["lea::plains"]);
    let before = crate_source(&dir, &store).unwrap();
    assert!(
        before.contains("pub const ISLAND: &str = \"Island\";"),
        "{before}"
    );
    assert!(!before.contains("lea::island::CARD"), "{before}");

    scratch.write(
        "cards_1993/lea/island.rs",
        "use names::ISLAND;\npub mod scenarios {}",
    );
    scratch.write("cards_1993/apc/fire_ice.rs", "names::FIRE_ICE");
    assert_eq!(
        modules(&dir),
        ["apc::fire_ice", "lea::island", "lea::plains"]
    );
    let after = crate_source(&dir, &store).unwrap();
    for line in [
        "#[allow(clippy::doc_markdown)]\n#[path = \"../crate/apc\"]\npub mod apc {",
        "    pub mod island;",
        "    &apc::fire_ice::CARD,\n    &lea::island::CARD,\n    &lea::plains::CARD,",
        "#[cfg(clippy)]\nconst _: () = lea::island::CARD.assert_well_formed();",
        "    (\"Fire // Ice\", &[]),",
        "    (\"Island\", lea::island::scenarios::SCENARIOS),",
        "    pub const FIRE_ICE: &str = \"Fire // Ice\";",
        "    pub const FireIce: &str = \"Fire // Ice\";",
    ] {
        assert!(after.contains(line), "no {line:?} in:\n{after}");
    }

    scratch.write("not_a_crate/lea/island.rs", "");
    let crates: Vec<String> = set_crates(&scratch.0)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(crates, ["cards_1993"]);
    let tables = registry_source(&crates);
    assert!(tables.contains("    &cards_1993::CARDS,\n"), "{tables}");
    assert!(tables.contains("    &cards_1993::SCENARIOS,\n"), "{tables}");
}

#[test]
fn registry_watches_set_membership_and_lists_current_set_crates() {
    assert_eq!(
        REGISTRY_WATCH_DIRECTIVES,
        [
            "cargo:rerun-if-changed=../../../data/set-groups.json",
            "cargo:rerun-if-changed=src",
        ]
    );

    let mut crates = vec![String::from("cards_1993"), String::from("cards_1994")];
    let check_tables = |crates: &[String], expected: &[&str]| {
        let source = registry_source(crates);
        for table in ["CARDS", "SCENARIOS", "STORE_CARDS"] {
            let suffix = format!("::{table},");
            let names: Vec<_> = source
                .lines()
                .filter_map(|line| line.trim().strip_prefix('&')?.strip_suffix(&suffix))
                .collect();
            assert_eq!(names, expected, "{table}");
        }
    };

    check_tables(&crates, &["cards_1993", "cards_1994"]);
    crates.push(String::from("cards_1995"));
    check_tables(&crates, &["cards_1993", "cards_1994", "cards_1995"]);
    crates.remove(1);
    check_tables(&crates, &["cards_1993", "cards_1995"]);
    crates[1] = String::from("cards_1995_h1");
    check_tables(&crates, &["cards_1993", "cards_1995_h1"]);
}

/// `vellum_card_names` names every card of the store, whether or not it has a file, so that no card file is one of its inputs.
#[test]
fn the_names_crate_names_every_card_of_the_store() {
    let store = Store::parse(&store_text()).unwrap();
    let names = names_source(&store);
    for line in [
        "pub const FIRE_ICE: &str = \"Fire // Ice\";",
        "pub const ISLAND: &str = \"Island\";",
        "pub const LIM_DULS_VAULT: &str = \"Lim-D\u{fb}l's Vault\";",
        // An alias, as a double-faced card's front face is.
        "pub const ICE: &str = \"Ice\";",
    ] {
        assert!(names.contains(line), "no {line:?} in:\n{names}");
    }
}

#[test]
fn a_misspelled_file_or_constant_fails_the_build() {
    let scratch = Scratch::new("misspelled");
    let store = Store::parse(&store_text()).unwrap();
    scratch.write("lea/iland.rs", "");
    assert!(
        crate_source(&scratch.0, &store)
            .unwrap_err()
            .contains("lea/iland.rs")
    );
    std::fs::remove_file(scratch.0.join("lea/iland.rs")).unwrap();
    scratch.write("lea/island.rs", "names::PLANES");
    assert!(
        crate_source(&scratch.0, &store)
            .unwrap_err()
            .contains("names::PLANES")
    );
}

/// Every name in the real store can be spelled, so a refresh that brings a new accented
/// letter fails here and not in a build script.
#[test]
fn every_card_in_the_store_has_a_module() {
    Store::parse(&vellum_test_files::read_to_string("data/card-store.tsv").unwrap()).unwrap();
}

/// A shared token has no card to select one printing, so its printings must agree.
#[test]
fn a_shared_token_rejects_conflicting_printings() {
    let store = Store::parse(&store_text()).unwrap();
    let shared = Scratch::new("printed-shared");
    shared.write("tokens.rs", "printed::token::HUMAN_TOKEN");
    let subtypes = subtypes();
    let error = shared_source(&shared.0, &mut Printed::new(&store, &subtypes)).unwrap_err();
    assert!(error.contains("printings of Human Token differ"), "{error}");
    assert!(
        error.contains("printed::token::HUMAN_TOKEN_W (Token::HumanTokenW)")
            && error.contains("printed::token::HUMAN_TOKEN_R (Token::HumanTokenR)"),
        "{error}"
    );
}

/// Two cards of one crate that make printings of one token name that differ each name their
/// own printing with a constant suffixed by its colors. A file that spells the bare constant
/// gets the face its own card makes, whatever the other files' cards make, two such files
/// whose cards make different faces fail with the suffixed constants, and a file naming a
/// printing its own card does not make fails too.
#[test]
fn two_printings_of_one_token_name_share_a_crate() {
    let store = Store::parse(&store_text()).unwrap();
    let scratch = Scratch::new("token-printings");
    scratch.write("lea/test_muster.rs", "Token::HumanTokenW");
    scratch.write("lea/test_rally.rs", "printed::token::HUMAN_TOKEN_R");
    let source = crate_source(&scratch.0, &store).unwrap();
    for wanted in [
        "pub const HUMAN_TOKEN_W: vellum_card::Face = vellum_card::Face::EMPTY",
        "pub const HUMAN_TOKEN_R: vellum_card::Face = vellum_card::Face::EMPTY",
        "pub const HumanTokenW: vellum_card::Face = printed::token::HUMAN_TOKEN_W;",
        "pub const HumanTokenR: vellum_card::Face = printed::token::HUMAN_TOKEN_R;",
    ] {
        assert!(source.contains(wanted), "{wanted} in {source}");
    }
    assert!(!source.contains("HUMAN_TOKEN:"), "{source}");

    scratch.write("lea/test_rally.rs", "Token::HumanToken");
    let source = crate_source(&scratch.0, &store).unwrap();
    assert!(
        source.contains("pub const HumanToken: vellum_card::Face = printed::token::HUMAN_TOKEN;"),
        "{source}"
    );

    scratch.write("lea/test_muster.rs", "Token::HumanToken");
    let error = crate_source(&scratch.0, &store).unwrap_err();
    assert!(
        error.contains("printings of Human Token differ")
            && error.contains("printed::token::HUMAN_TOKEN_W (Token::HumanTokenW)"),
        "{error}"
    );
    scratch.write("lea/test_muster.rs", "Token::HumanTokenW");

    scratch.write("lea/test_rally.rs", "printed::token::HUMAN_TOKEN_W");
    let error = crate_source(&scratch.0, &store).unwrap_err();
    assert!(
        error.contains(
            "test_rally.rs: printed::token::HUMAN_TOKEN_W: this file's card makes no \
                        Human Token with that face"
        ),
        "{error}"
    );

    // Whether a name's constants are suffixed is decided by every card of the crate's sets,
    // with a file or not, so a lone file names its printing as it will once both have files.
    std::fs::remove_file(scratch.0.join("lea/test_rally.rs")).unwrap();
    let sets = ["lea".to_string()];
    let group = Group {
        sets: &sets,
        keywords: Group::NONE.keywords,
    };
    let source = set_crate_source(
        &scratch.0,
        "../crate",
        &group,
        &mut Printed::new(&store, &subtypes()),
    )
    .unwrap();
    assert!(source.contains("pub const HUMAN_TOKEN_W:"), "{source}");
}

/// A card file never types what its record prints, and a face the engine cannot hold fails
/// the build by name.
#[test]
fn typed_or_unknown_characteristics_fail_the_build() {
    let scratch = Scratch::new("typed");
    let store = Store::parse(&store_text()).unwrap();
    scratch.write("lea/island.rs", "printed::ISLAND.types(Types::LAND)");
    let error = crate_source(&scratch.0, &store).unwrap_err();
    let island = scratch.0.join("lea").join("island.rs");
    assert!(
        error.starts_with(&format!("{}: ", island.display())) && error.contains(".types("),
        "{error}"
    );
    std::fs::remove_file(island).unwrap();
    scratch.write("lea/plains.rs", "printed::PLAINS");
    let without_plains = Subtypes::named(&["Island"]);
    let error = set_crate_source(
        &scratch.0,
        "..",
        &Group::NONE,
        &mut Printed::new(&store, &without_plains),
    )
    .unwrap_err();
    assert!(
        error.contains("Plains: no subtype Plains in data/catalogs.json"),
        "{error}"
    );
}

/// A face with changeling, a characteristic-defining ability, prints every creature type, with
/// its printed ones too, and so does one that says the ability in words of itself; reminder text
/// and other words don't make one.
#[test]
fn a_changeling_face_is_every_creature_type() {
    let face = |text: &str| -> vellum_card_store::Face {
        serde_json::from_str(&face(
            "Shapeshifter",
            "Creature — Human",
            &format!(",\"oracle_text\":{text:?}"),
        ))
        .unwrap()
    };
    let every = "\n    .subtypes(vellum_card::Subtypes::every(vellum_card::Types::CREATURE)\
                 .union(vellum_card::Subtypes::of(&[vellum_card::Subtype::Human])))";
    for text in [
        "Changeling (This card is every creature type.)",
        "Flying, changeling",
        "Shapeshifter is every creature type (even if this card isn't on the battlefield).",
    ] {
        let source = face_source(&face(text), 0, &subtypes()).unwrap();
        assert!(source.contains(every), "{text}: {source}");
    }
    let human = "\n    .subtypes(vellum_card::Subtypes::of(&[vellum_card::Subtype::Human]))";
    for text in [
        "Creatures you control have changeling.",
        "Enchanted creature is every creature type.",
        "Shapeshifter is every creature type until end of turn.",
    ] {
        let source = face_source(&face(text), 0, &subtypes()).unwrap();
        assert!(source.contains(human), "{text}: {source}");
    }
}

#[test]
fn a_devoid_face_keeps_its_mana_colors_for_the_layers() {
    let face: vellum_card_store::Face = serde_json::from_str(&face(
        "Test Creature",
        "Creature",
        r#","mana_cost":"{1}{G}","colors":[],"oracle_text":"Devoid (This card has no color.)""#,
    ))
    .unwrap();
    let source = face_source(&face, 0, &subtypes()).unwrap();
    assert!(
        source
            .contains(r#".colors(vellum_card::Colors(vellum_card::mana("{1}{G}").color_bits()))"#),
        "{source}"
    );
}

/// A transforming double-faced token keeps its back as the face it transforms into, and each
/// of two tokens printed on one card, as the Role tokens Monster and Sorcerer are, is a token
/// of its own, from the real store.
#[test]
fn the_incubator_has_two_faces_and_a_monster_role_is_one_token() {
    let store =
        Store::parse(&vellum_test_files::read_to_string("data/card-store.tsv").unwrap()).unwrap();
    let shared = Scratch::new("printed-tokens");
    shared.write(
        "tokens.rs",
        "Token::IncubatorToken TokenBack::IncubatorToken Token::Monster Token::Sorcerer",
    );
    let subtypes = Subtypes::named(&["Incubator", "Phyrexian", "Aura", "Role"]);
    let source = shared_source(&shared.0, &mut Printed::new(&store, &subtypes)).unwrap();
    let constant = |name: &str| {
        let start = source
            .find(&format!("pub const {name}: vellum_card::Face = "))
            .unwrap_or_else(|| panic!("no {name} in {source}"));
        source[start..].split_once(";\n").unwrap().0.to_owned()
    };
    let incubator = constant("INCUBATOR_TOKEN");
    assert!(
        incubator.contains(".named(\"Incubator Token\")"),
        "{incubator}"
    );
    assert!(!incubator.contains(".for_shape("), "{incubator}");
    let phyrexian = constant("INCUBATOR_TOKEN_BACK");
    assert!(
        phyrexian.contains(".named(\"Phyrexian Token\")")
            && phyrexian.contains(".power_toughness(0, 0)")
            && phyrexian.contains(
                ".for_shape(vellum_card::definition::Shape::Transforming, \
                 vellum_card::FaceIx::BACK)"
            ),
        "{phyrexian}"
    );
    let monster = constant("MONSTER");
    assert!(
        monster.contains(".named(\"Monster\")")
            && monster.contains("vellum_card::Subtype::Aura, vellum_card::Subtype::Role")
            && !monster.contains(".for_shape("),
        "{monster}"
    );
    let sorcerer = constant("SORCERER");
    assert!(sorcerer.contains(".named(\"Sorcerer\")"), "{sorcerer}");
    assert!(
        source.contains(
            "pub const IncubatorToken: vellum_card::Face = printed::token::INCUBATOR_TOKEN_BACK;"
        ),
        "{source}"
    );
}
