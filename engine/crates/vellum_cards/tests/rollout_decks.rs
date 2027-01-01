//! The decks of the rollout cost index (`docs/rollout-cost.md`), one file each under
//! `vellum_bench/rollout-decks/<format>/`: the engine knows every card of each, and deals a
//! game with it.

use crate::fixtures::formats::COMMANDER_FORMAT;

use vellum_cards::CARDS;
use vellum_engine::{Format, GameTable, Large, Profile, State};

const DECKS: &str = "engine/crates/vellum_bench/rollout-decks";

/// A list's `<count> <name>` entries.
type List = Vec<(u8, &'static str)>;

/// A deck file's lines before the first blank line, and those after it: the sideboard, or a
/// Commander deck's commanders. Panics at a card that the engine doesn't have.
fn deck(path: &str) -> (List, List) {
    let text = vellum_test_files::read_to_string(path).unwrap();
    let (main, rest) = text.split_once("\n\n").unwrap_or((&text, ""));
    let parse = |part: &str| {
        part.lines()
            .map(|line| {
                let (count, name) = line.split_once(' ').expect("a <count> <name> line");
                let card = CARDS.get(name).unwrap_or_else(|| panic!("{path}: {name}"));
                assert_eq!(card.name, name, "{path}");
                (count.parse().unwrap(), card.name)
            })
            .collect()
    };
    (parse(main), parse(rest))
}

fn size(list: &List) -> u32 {
    list.iter().map(|(n, _)| u32::from(*n)).sum()
}

/// Deals a mirror of each of `format`'s decks with its sideboard.
fn constructed(format: &str, keys: [&str; 8]) {
    for key in keys {
        let (main, sideboard) = deck(&format!("{DECKS}/{format}/{key}.txt"));
        assert!(size(&main) >= 60, "{key}");
        assert_eq!(size(&sideboard), 15, "{key}");
        let t =
            GameTable::with_sideboards(Format::constructed(), &CARDS, [&main; 2], [&sideboard; 2])
                .unwrap_or_else(|e| panic!("{key}: {e:?}"));
        assert!(State::<Large>::deal(&t, 1, Profile::SMART).is_ok(), "{key}");
    }
}

/// Deals the eight decks of `format` into two four-seat games.
fn commander(format: &str, keys: [&str; 8]) {
    for pod in keys.chunks(4) {
        let decks: Vec<_> = pod
            .iter()
            .map(|key| deck(&format!("{DECKS}/{format}/{key}.txt")))
            .collect();
        for ((main, leaders), key) in decks.iter().zip(pod) {
            assert_eq!(size(main) + size(leaders), 100, "{key}");
            assert!((1..=2).contains(&size(leaders)), "{key}");
        }
        let mains: Vec<&[_]> = decks.iter().map(|(main, _)| main.as_slice()).collect();
        let leaders: Vec<&[_]> = decks.iter().map(|(_, l)| l.as_slice()).collect();
        let t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &mains, &leaders, &[])
            .unwrap_or_else(|e| panic!("{pod:?}: {e:?}"));
        assert!(
            State::<Large>::deal(&t, 1, Profile::SMART).is_ok(),
            "{pod:?}"
        );
    }
}

#[test]
fn the_engine_deals_every_modern_rollout_deck() {
    constructed(
        "modern",
        [
            "uw-control",
            "living-end",
            "pinnacle-affinity",
            "scepter-chant",
            "amulet-titan",
            "boros-aggro",
            "esper-blink",
            "golgari-necrodominance",
        ],
    );
}

#[test]
fn the_engine_deals_every_pauper_rollout_deck() {
    constructed(
        "pauper",
        [
            "dimir-faeries",
            "tireless-tribe",
            "elves",
            "mono-blue-delver",
            "balustrade-spy",
            "jund-wildfire",
            "make-it-so-storm",
            "white-weenie",
        ],
    );
}

#[test]
fn the_engine_deals_every_cedh_rollout_deck() {
    commander(
        "cedh",
        [
            "vivi",
            "mairsil",
            "geist-of-saint-thalia",
            "ral",
            "kinnan",
            "rograkh-silas",
            "rograkh-thrasios",
            "rowan",
        ],
    );
}

#[test]
fn the_engine_deals_every_casual_commander_rollout_deck() {
    commander(
        "commander",
        [
            "breed-lethality",
            "faceless-menace",
            "undead-unleashed",
            "sliver-swarm",
            "most-wanted",
            "tricky-terrain",
            "jeskai-striker",
            "blight-curse",
        ],
    );
}

#[test]
fn the_engine_knows_every_card_of_the_rollout_cube() {
    let (cube, _) = deck(&format!("{DECKS}/cube/mtgo-vintage-cube.txt"));
    assert_eq!(size(&cube), 540);
}
