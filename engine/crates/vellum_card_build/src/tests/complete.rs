//! The cards complete from the card store (`complete.rs`): the rule, and the definitions a set
//! crate's build writes for them.

use std::collections::HashMap;

use super::{Scratch, face, record};
use crate::catalogs::Catalogs;
use crate::complete::{Group, Keywords, complete_from_store, face_source, group_sets};
use crate::files::card_files;
use crate::names::{constant, set_module};
use crate::printed::{Subtypes, faces};
use crate::store::Store;
use crate::{Printed, set_crate_source};

/// The keywords of a `Keywords` bitset written as `vellum_card` writes it.
fn keywords() -> Keywords {
    Keywords::parse(
        "bitset! {\n    Keywords(u64) {\n        /// Doc.\n        FIRST_STRIKE = 0,\n        \
         FLYING = 8,\n        VIGILANCE = 10,\n    }\n}\n",
    )
    .unwrap()
}

/// A single-faced card of `type_line`, `cost` and Oracle `text`.
fn card(name: &str, type_line: &str, cost: &str, text: &str) -> vellum_card_store::Record {
    let rest = format!(
        ",\"mana_cost\":\"{cost}\",\"oracle_text\":\"{text}\",\"power\":\"2\",\"toughness\":\"2\""
    );
    let line = record(
        "card",
        name,
        "c",
        Some("lea"),
        &[&face(name, type_line, &rest)],
    );
    let (_, value) = line.trim_end().split_once('\t').unwrap();
    serde_json::from_str(value).unwrap()
}

#[test]
fn the_rule_reads_the_engines_keywords_from_its_source() {
    let source =
        vellum_test_files::read_to_string("engine/crates/vellum_card/src/characteristics.rs")
            .unwrap();
    let engine = Keywords::parse(&source).unwrap();
    let flyer = card("Wind Drake", "Creature — Drake", "{2}{U}", "Flying");
    assert_eq!(
        complete_from_store(&flyer, &engine).map(|c| c.keywords),
        Some(vec!["FLYING"])
    );
    let striker = card("Fencer", "Creature — Human", "{W}", "First strike");
    assert_eq!(
        complete_from_store(&striker, &engine).map(|c| c.keywords),
        Some(vec!["FIRST_STRIKE"])
    );
}

/// A keyword that is also an ability writes the ability after the keywords, a "Bushido N"
/// line is an ability with its number, and exalted and battle cry are abilities.
#[test]
fn keywords_with_abilities_and_bushido_are_complete() {
    let source =
        vellum_test_files::read_to_string("engine/crates/vellum_card/src/characteristics.rs")
            .unwrap();
    let engine = Keywords::parse(&source).unwrap();
    let cavalry = card(
        "Benalish Cavalry",
        "Creature — Human Knight",
        "{1}{W}",
        "Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)",
    );
    let completed = complete_from_store(&cavalry, &engine).unwrap();
    assert_eq!(completed.keywords, vec!["FLANKING"]);
    assert_eq!(
        face_source("BenalishCavalry", &completed),
        "Printed::BenalishCavalry.keywords(vellum_card::Keywords::FLANKING)\
         .abilities(&[vellum_card::Ability::flanking()])"
    );
    let samurai = card(
        "Samurai",
        "Creature — Human Samurai",
        "{W}{W}",
        "Bushido 2\\nFlying",
    );
    let completed = complete_from_store(&samurai, &engine).unwrap();
    assert_eq!(
        face_source("Samurai", &completed),
        "Printed::Samurai.keywords(vellum_card::Keywords::FLYING)\
         .abilities(&[vellum_card::Ability::bushido(2)])"
    );
    let pest = card(
        "Pest",
        "Artifact Creature — Pest",
        "{1}",
        "Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)\\nExalted",
    );
    let completed = complete_from_store(&pest, &engine).unwrap();
    assert_eq!(
        face_source("Pest", &completed),
        "Printed::Pest.abilities(&[vellum_card::Ability::battle_cry(), \
         vellum_card::Ability::exalted()])"
    );
    for text in ["Bushido 0", "Bushido 16", "Bushido X"] {
        let samurai = card("Samurai", "Creature — Human Samurai", "{W}", text);
        assert_eq!(complete_from_store(&samurai, &engine), None, "{text}");
    }
}

#[test]
fn decayed_from_the_store_links_the_attack_trigger_to_its_sacrifice() {
    let source =
        vellum_test_files::read_to_string("engine/crates/vellum_card/src/characteristics.rs")
            .unwrap();
    let engine = Keywords::parse(&source).unwrap();
    let zombie = card("Zombie", "Creature — Zombie", "{B}", "Decayed");
    let completed = complete_from_store(&zombie, &engine).unwrap();
    assert_eq!(completed.keywords, ["DECAYED"]);
    assert_eq!(
        completed.abilities,
        [
            "vellum_card::Ability::DECAYED[0]",
            "vellum_card::Ability::DECAYED[1]"
        ]
    );

    let knight = card("Knight", "Creature — Knight", "{1}{B}", "Flanking, decayed");
    let completed = complete_from_store(&knight, &engine).unwrap();
    assert_eq!(completed.keywords, ["FLANKING", "DECAYED"]);
    assert_eq!(
        completed.abilities,
        [
            "vellum_card::Ability::flanking()",
            "vellum_card::Ability::decayed(2)",
            "vellum_card::Ability::decayed_sacrifice()"
        ]
    );
}

#[test]
fn a_creature_with_no_text_or_only_keywords_is_complete() {
    let k = keywords();
    let bear = card("Bear", "Creature — Bear", "{1}{G}", "");
    assert_eq!(
        complete_from_store(&bear, &k).map(|c| c.keywords),
        Some(vec![])
    );
    let angel = card(
        "Angel",
        "Creature — Angel",
        "{3}{W}{W}",
        "Flying, vigilance",
    );
    assert_eq!(
        complete_from_store(&angel, &k).map(|c| c.keywords),
        Some(vec!["FLYING", "VIGILANCE"])
    );
    // Reminder text is no ability (CR 207.2a); a keyword per line reads as a list.
    let reminded = card(
        "Drake",
        "Artifact Creature — Drake",
        "{4}",
        "Flying (It can't be blocked except by creatures with flying or reach.)\\nVigilance",
    );
    assert_eq!(
        complete_from_store(&reminded, &k).map(|c| c.keywords),
        Some(vec!["FLYING", "VIGILANCE"])
    );
    // Hybrid costs of two colors or of one are ones the engine holds, and so is a Phyrexian one.
    let hybrid = card("Hybrid", "Creature — Elf", "{1}{G/W}", "");
    assert_eq!(
        complete_from_store(&hybrid, &k).map(|c| c.keywords),
        Some(vec![])
    );
    let monocolored = card("Monocolored", "Creature — Elf", "{1}{2/G}", "");
    assert_eq!(
        complete_from_store(&monocolored, &k).map(|c| c.keywords),
        Some(vec![])
    );
    let phyrexian = card("Phyrexian", "Creature — Elf", "{1}{G/P}", "");
    assert_eq!(
        complete_from_store(&phyrexian, &k).map(|c| c.keywords),
        Some(vec![])
    );
    let both = card("Hybrid Phyrexian", "Creature — Elf", "{1}{G}{G/U/P}{U}", "");
    assert_eq!(
        complete_from_store(&both, &k).map(|c| c.keywords),
        Some(vec![])
    );
}

#[test]
fn anything_more_needs_a_file() {
    let k = keywords();
    let needs_file = [
        // A keyword the engine lacks.
        card("Trampler", "Creature — Beast", "{G}", "Trample"),
        // An ability that is not a keyword.
        card(
            "Pinger",
            "Creature — Wizard",
            "{R}",
            "Flying\\nWhen this enters, draw a card.",
        ),
        // A mana cost the engine cannot hold.
        card("Half", "Creature — Elf", "{HW}", ""),
        // No creature.
        card("Wall Art", "Artifact", "{1}", ""),
    ];
    for record in &needs_file {
        assert_eq!(
            complete_from_store(record, &k).map(|c| c.keywords),
            None,
            "{}",
            record.name
        );
    }
    let mut token = card("Bear Token", "Token Creature — Bear", "", "");
    token.first_set = None;
    assert_eq!(complete_from_store(&token, &k).map(|c| c.keywords), None);
}

/// A set crate writes a definition for each complete card of its sets that has no file, and
/// leaves one with a file to the file.
#[test]
fn a_set_crate_defines_its_complete_cards_without_files() {
    let rest = ",\"mana_cost\":\"{1}{G}\",\"colors\":[\"G\"],\"power\":\"2\",\"toughness\":\"2\"";
    let flyer = ",\"mana_cost\":\"{2}{U}\",\"oracle_text\":\"Flying\",\"colors\":[\"U\"],\
                 \"power\":\"2\",\"toughness\":\"2\"";
    let mut lines = [
        record(
            "card",
            "Bear",
            "b",
            Some("lea"),
            &[&face("Bear", "Creature — Bear", rest)],
        ),
        record(
            "card",
            "Drake",
            "d",
            Some("lea"),
            &[&face("Drake", "Creature — Drake", flyer)],
        ),
        record(
            "card",
            "Elk",
            "e",
            Some("lea"),
            &[&face("Elk", "Creature — Elk", rest)],
        ),
        record(
            "card",
            "Other",
            "o",
            Some("mir"),
            &[&face("Other", "Creature — Bear", rest)],
        ),
    ];
    lines.sort();
    let store = Store::parse(&lines.concat()).unwrap();
    let scratch = Scratch::new("complete");
    scratch.write(
        "lea/elk.rs",
        "use crate::Printed;\npub static CARD: vellum_card::CardDef = Printed::Elk.card();\n",
    );
    let sets = vec!["lea".to_string()];
    let k = keywords();
    let group = Group {
        sets: &sets,
        keywords: &k,
        only: None,
    };
    let named = crate::printed::Subtypes::named(&["Bear", "Drake", "Elk"]);
    let source =
        set_crate_source(&scratch.0, "..", &group, &mut Printed::new(&store, &named)).unwrap();
    assert!(source.contains(
        "pub static BEAR: vellum_card::CardDef = Printed::Bear.card();\n\
         #[cfg(clippy)]\nconst _: () = BEAR.assert_well_formed();"
    ));
    assert!(source.contains("Printed::Drake.keywords(vellum_card::Keywords::FLYING).card()"));
    assert!(source.contains("    &store::BEAR,\n    &store::DRAKE,\n];"));
    assert!(!source.contains("store::ELK"), "the file defines Elk");
    assert!(!source.contains("OTHER"), "Other is of another group");
}

/// Every group with a card complete from the real store has a set crate, whose build defines
/// it. `just card crates` writes the crates by Python's copy of the rule (`store_cards.py`), so
/// were the two rules to drift, a card this rule completes could have no crate and be no card
/// at all. Also prints how many cards are complete, which the plan reports.
#[test]
fn every_card_complete_from_the_store_has_a_crate() {
    let root = vellum_test_files::root().unwrap();
    let store =
        Store::parse(&vellum_test_files::read_to_string("data/card-store.tsv").unwrap()).unwrap();
    let groups = vellum_test_files::read_to_string("data/set-groups.json").unwrap();
    let engine = Keywords::parse(
        &vellum_test_files::read_to_string(crate::complete::KEYWORDS_SOURCE).unwrap(),
    )
    .unwrap();
    let catalogs = crate::catalogs::Catalogs::parse(
        &vellum_test_files::read_to_string("data/catalogs.json").unwrap(),
    )
    .unwrap();
    // `card_files` lists each set crate's directory itself; opening `engine/cards` through the
    // helper makes the whole folder an input of this test.
    vellum_test_files::read_dir("engine/cards").unwrap();
    let subtypes = crate::printed::Subtypes::of_catalogs(&catalogs);
    let parsed: serde_json::Value = serde_json::from_str(&groups).unwrap();
    let (mut complete, mut with_files) = (0, 0);
    for group in parsed["groups"].as_array().unwrap() {
        let name = group["crate"].as_str().unwrap();
        let sets = group_sets(&groups, name).unwrap();
        let files: Vec<String> = card_files(&root.join("engine/cards").join(name))
            .into_iter()
            .map(|f| store.in_set(&f.set, &f.module).unwrap().to_string())
            .collect();
        for card in store.first_printed_in(&sets) {
            let record = store.card(card).unwrap();
            if complete_from_store(&record, &engine).is_some() && faces(&record, &subtypes).is_ok()
            {
                complete += 1;
                with_files += usize::from(files.iter().any(|f| f == card));
                assert!(
                    root.join("engine/cards")
                        .join(name)
                        .join("Cargo.toml")
                        .is_file(),
                    "{card} is complete from the store, but its group {name} has no set crate: \
                     run `just card crates`, and if that writes none, make store_cards.py's rule \
                     agree with vellum_card_build's complete.rs"
                );
            }
        }
        assert!(sets.iter().all(|s| !set_module(s).is_empty()));
    }
    println!("cards complete from the store: {complete}, of which {with_files} have files");
    assert!(complete > 0);
}

/// Two cards of one set crate that print a face of the same name share its `Printed` constant, so
/// the crate builds only if both print it alike. Two landings can each add one of the cards and
/// build alone, and `ignite land` does not build them together. This test compares every such pair
/// in the card store, whether or not either card has a file yet.
#[test]
fn cards_of_one_crate_print_a_shared_face_alike() {
    let store = vellum_test_files::read_to_string("data/card-store.tsv").unwrap();
    let store = Store::parse(&store).unwrap();
    let catalogs = vellum_test_files::read_to_string("data/catalogs.json").unwrap();
    let subtypes = Subtypes::of_catalogs(&Catalogs::parse(&catalogs).unwrap());
    let groups = vellum_test_files::read_to_string("data/set-groups.json").unwrap();
    let names: serde_json::Value = serde_json::from_str(&groups).unwrap();
    let (mut shared, mut differ) = (0, Vec::new());
    for group in names["groups"].as_array().unwrap() {
        let group = group["crate"].as_str().unwrap();
        let sets = group_sets(&groups, group).unwrap();
        let mut seen: HashMap<String, (&str, String)> = HashMap::new();
        for name in store.first_printed_in(&sets) {
            // A card with a face the engine cannot hold cannot have a file.
            let Ok(faces) = faces(&store.card(name).unwrap(), &subtypes) else {
                continue;
            };
            for (face, source) in faces {
                let Ok(constant) = constant(&face) else {
                    continue;
                };
                let Some((other, first)) = seen.get(&constant) else {
                    seen.insert(constant, (name, source));
                    continue;
                };
                shared += 1;
                if *first != source {
                    differ.push(format!("{group}: {face} of {other} and of {name}"));
                }
            }
        }
    }
    assert!(shared > 0, "no two cards of a crate share a face");
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}
