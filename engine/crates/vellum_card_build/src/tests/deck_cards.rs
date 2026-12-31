//! Which cards the count benchmarks compile.

use super::{Scratch, face, record};
use crate::complete::{Group, Keywords};
use crate::deck_cards::DeckCards;
use crate::printed::Subtypes;
use crate::store::Store;
use crate::{Printed, set_crate_source};

/// The file of the Commander decklists, which a checkout always has.
const COMMANDER_LISTS: &str = "engine/crates/vellum_card_names/src/commander_decks.rs";

fn card(name: &str, set: &str, rest: &str) -> String {
    let front = face(name, "Creature — Human", "");
    let line = record("card", name, "1", Some(set), &[&front]);
    line.replace("\"layout\"", &format!("{rest}\"layout\""))
}

/// A decklist names Lead Card. Its file names a card of another crate and one of its own crate by
/// module, and only its scenario names Bystander. Its record says what it melds into.
#[test]
fn a_deck_build_has_the_decks_cards_and_what_their_definitions_name() {
    let meld = "\"meld\":{\"with\":\"Partner\",\"into\":\"Whole Card\"},";
    let store = Store::parse(
        &[
            card("Bystander", "lea", ""),
            card("Copied Card", "ice", ""),
            card("Dungeon Card", "lea", ""),
            card("Lead Card", "lea", meld),
            card("Whole Card", "lea", ""),
        ]
        .concat(),
    )
    .unwrap();
    let scratch = Scratch::new("deck-cards");
    let write = |path: &str, text: &str| scratch.write(path, text);
    write(
        "engine/crates/vellum_card_names/src/lib.rs",
        "pub const DECK: &[(u8, &str)] = &[(4, names::LEAD_CARD)];",
    );
    write(COMMANDER_LISTS, "");
    write("engine/cards/cards_1993/Cargo.toml", "");
    write("engine/cards/cards_1995/Cargo.toml", "");
    write(
        "engine/cards/cards_1993/lea/lead_card.rs",
        "// Unlike Card::Bystander.\n\
         use crate::lea::{\n    dungeon_card,\n};\n\
         const COPIED: &str = Card::CopiedCard;\n\
         pub mod scenarios {\n    const OTHER: &str = Card::Bystander;\n}\n",
    );
    write("engine/cards/cards_1993/lea/dungeon_card.rs", "");
    write("engine/cards/cards_1993/lea/bystander.rs", "");
    write("engine/cards/cards_1995/ice/copied_card.rs", "");

    let chosen = DeckCards::read(&scratch.0, &store).unwrap();
    for name in ["Lead Card", "Copied Card", "Dungeon Card", "Whole Card"] {
        assert!(chosen.has(name), "{name}");
    }
    assert!(!chosen.has("Bystander"));
    let cards = scratch.0.join("engine/cards");
    assert!(chosen.has_file(&cards.join("cards_1995/ice/copied_card.rs")));
    assert!(!chosen.has_file(&cards.join("cards_1993/lea/bystander.rs")));

    // Whole Card has no file, so a new one must run the build script again.
    let sources = chosen.sources(&scratch.0);
    assert!(sources.contains(&cards.join("cards_1993/lea")));
    assert!(sources.contains(&cards.join("cards_1995/ice/copied_card.rs")));
    assert!(!sources.contains(&cards.join("cards_1993/lea/bystander.rs")));
}

/// A card complete from the store has no file, and a deck build leaves it out unless a deck has it.
#[test]
fn a_deck_build_leaves_out_the_other_cards_complete_from_the_store() {
    let store = Store::parse(&[card("In Deck", "lea", ""), card("Spare", "lea", "")].concat());
    let store = store.unwrap();
    let scratch = Scratch::new("deck-store-cards");
    let lists = "engine/crates/vellum_card_names/src/lib.rs";
    scratch.write(lists, "names::IN_DECK");
    scratch.write(COMMANDER_LISTS, "");
    let chosen = DeckCards::read(&scratch.0, &store).unwrap();
    let subtypes = Subtypes::named(&["Human"]);
    let sets = ["lea".to_string()];
    let source = |only: Option<&DeckCards>| {
        let group = Group {
            sets: &sets,
            keywords: &Keywords::default(),
            only,
        };
        set_crate_source(
            &scratch.0,
            "..",
            &group,
            &mut Printed::new(&store, &subtypes),
        )
        .unwrap()
    };
    assert!(source(None).contains("&store::SPARE"));
    assert!(!source(Some(&chosen)).contains("&store::SPARE"));
    assert!(source(Some(&chosen)).contains("&store::IN_DECK"));
}

/// A card of two faces may have its file under its front face's name, and a decklist may name it so.
#[test]
fn a_deck_build_finds_a_file_named_after_a_face() {
    let faces = ["Front", "Back"].map(|name| face(name, "Creature — Human", ""));
    let both = record(
        "card",
        "Front // Back",
        "1",
        Some("lea"),
        &[&faces[0], &faces[1]],
    );
    let store = Store::parse(&format!(
        "card:Front\t{{\"alias\":\"Front // Back\",\"scryfall_id\":\"1\"}}\n{both}"
    ));
    let scratch = Scratch::new("deck-face-file");
    let lists = "engine/crates/vellum_card_names/src/lib.rs";
    scratch.write(lists, "names::FRONT");
    scratch.write(COMMANDER_LISTS, "");
    scratch.write("engine/cards/cards_1993/Cargo.toml", "");
    scratch.write("engine/cards/cards_1993/lea/front.rs", "");
    let chosen = DeckCards::read(&scratch.0, &store.unwrap()).unwrap();
    let file = scratch.0.join("engine/cards/cards_1993/lea/front.rs");
    assert!(chosen.has_file(&file));
}
