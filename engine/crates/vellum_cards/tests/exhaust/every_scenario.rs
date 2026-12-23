//! Every card's scenarios, split by card into one test for each part, which checks all that
//! holds of one card's scenarios:
//!
//! - the search to a depth from each one's end position keeps the invariants;
//! - the generated ones pass in every slot order, and are the same when generated again;
//! - an ability of the card resolves the same once its source has left ([`departing`]);
//! - each names only the cards it may ([`scenario_names`]), and no two of a card share a name.
//!
//! The generated scenarios grow with the card pool and with what the generator exercises, and a
//! test runs in a process of its own, so a test of one property over every card would pay to
//! generate them all again. Add a property of a card's scenarios to [`check`] instead. Each part
//! generates only its own cards' scenarios and checks them on one thread, so that the test
//! runner shares the parts among the cores.

use std::collections::BTreeMap;
use std::thread::available_parallelism;

use vellum_card::CardDef;
use vellum_card::definition::Shape;
use vellum_cards::card_check::plays_alike_in_every_slot_order;
use vellum_cards::{CARDS, derive, library, scenario_names};
use vellum_scenario::{Json, Scenario, checking_positions_once};

use super::{bounds, departing, payment, search, var};

/// Scenarios whose search finds a known rules bug too large to fix where it was found, each
/// with the bead that fixes it. The test prints them, and fails once one passes, so the list
/// stays current.
const SKIPPED: &[(&str, &str)] = &[];

/// The part that checks the scenarios of the card `name`: a hash (FNV-1a) of the name, so that
/// adding a card moves no other card to another part.
fn part_of(name: &str) -> usize {
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    usize::try_from(hash % PARTS.len() as u64).expect("a part")
}

/// Whether `name` is the card `card` names, by its whole name (`Fire // Ice`) or by the name of
/// one face (`Fire`), which is all a card file's header holds.
fn names_card(card: &str, name: &str) -> bool {
    card.eq_ignore_ascii_case(name)
        || name
            .split(" // ")
            .any(|face| card.eq_ignore_ascii_case(face))
}

/// One part's cards, or the one card `VELLUM_EXHAUST_CARD` names, with their scenarios.
struct Part {
    /// The scenarios the search starts from: the hand-written and generated ones
    /// ([`vellum_cards::derive`]), those of [`payment`], and the rules library's scenarios of the
    /// shared-deck format by the card that has the effect, so that the search also starts from
    /// positions with one shared library and graveyard.
    searched: Vec<(&'static str, &'static Scenario)>,
    /// Each card file's generated scenarios.
    generated: Vec<(&'static CardDef, &'static [Scenario])>,
    /// Every list of hand-written, rules library and generated scenarios, by card.
    listed: Vec<(&'static str, &'static [Scenario])>,
}

/// Generates the scenarios of the cards of `part`, once each, and collects the others they have.
/// `card` limits them to one card's.
fn load(part: usize, card: Option<&str>) -> Part {
    let mut known = false;
    let mut wanted = |name: &str| {
        let named = card.is_none_or(|card| names_card(card, name));
        known |= named;
        named && part_of(name) == part
    };
    let mut searched = Vec::new();
    let mut generated = Vec::new();
    let mut listed = Vec::new();
    for &(name, scenarios) in vellum_cards::scenarios() {
        if wanted(name) {
            searched.extend(scenarios.iter().map(|scenario| (name, scenario)));
            listed.push((name, scenarios));
        }
    }
    for &(name, scenarios) in payment::scenarios() {
        if wanted(name) {
            searched.extend(scenarios.iter().map(|scenario| (name, scenario)));
        }
    }
    for &def in CARDS.cards() {
        if wanted(def.name) {
            let scenarios = derive::of_card(def);
            searched.extend(scenarios.iter().map(|scenario| (def.name, scenario)));
            generated.push((def, scenarios));
            listed.push((def.name, scenarios));
        }
    }
    for (name, scenarios) in library::by_card() {
        if wanted(name) {
            let shared = scenarios.iter().filter(|s| s.setup.shared.is_some());
            searched.extend(shared.map(|scenario| (name, scenario)));
            listed.push((name, scenarios));
        }
    }
    assert!(known, "no card named {card:?}");
    Part {
        searched,
        generated,
        listed,
    }
}

/// The scenarios searched for the card with the whole name `card`.
pub(super) fn scenarios_of(card: &str) -> Vec<(&'static str, &'static Scenario)> {
    load(part_of(card), Some(card)).searched
}

/// What the search from `scenarios` finds that [`SKIPPED`] does not list.
fn search_failures(scenarios: &[(&'static str, &'static Scenario)], threads: usize) -> Vec<String> {
    let mut failures = search(scenarios, bounds(), threads);
    let is_of = |failure: &str, name: &str| failure.contains(&format!("// {name}:"));
    for (name, bug) in SKIPPED {
        if scenarios.iter().any(|(_, scenario)| scenario.name == *name) {
            println!("skipping {name} ({bug})");
            assert!(
                failures.iter().any(|failure| is_of(failure, name)),
                "{name} passes now: take it off the skip list"
            );
        }
    }
    failures.retain(|failure| !SKIPPED.iter().any(|(name, _)| is_of(failure, name)));
    failures
}

/// What is wrong with the generated scenarios of `def`. A card has some, each passes in the
/// strict runner under each numbering of the slots, as a hand-written one must, and generation
/// reads the definition and nothing else, so generating again gives the same ones.
fn generated_failures(def: &'static CardDef, scenarios: &[Scenario]) -> Vec<String> {
    let mut failures: Vec<String> = scenarios
        .iter()
        .filter_map(|scenario| plays_alike_in_every_slot_order(def.name, scenario))
        .collect();
    // The combined back face of a meld pair is never a card in a hand or deck, so the generator
    // has no position to start it from. Nothing can read what a Rust body does.
    if scenarios.is_empty() && def.shape != Shape::Melded && !derive::has_custom_body(def) {
        failures.push(format!("{} has no generated scenario", def.name));
    }
    let json = |scenarios: &[Scenario]| {
        let scenarios: Vec<Json<Scenario>> = scenarios.iter().map(Json).collect();
        serde_json::to_string(&scenarios).expect("serializes")
    };
    if json(derive::of_card(def)) != json(scenarios) {
        failures.push(format!(
            "{} generates other scenarios the second time",
            def.name
        ));
    }
    failures
}

/// The names that two scenarios of one card share. The `oracle` listing and the release train
/// key each scenario by card and name, so a copy (for example one in the card's own file and one
/// in a shared library file) shows up as a duplicate check, and a copy with different inputs
/// would block a train.
fn duplicate_names(listed: &[(&'static str, &'static [Scenario])]) -> Vec<String> {
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for &(card, scenarios) in listed {
        for scenario in scenarios {
            *counts.entry((card, scenario.name)).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter(|&(_, n)| n > 1)
        .map(|((card, name), n)| {
            format!(
                "{card}: {n} scenarios are named \"{name}\". Keep the one in the card's own \
                 file and delete the others, or rename them."
            )
        })
        .collect()
}

/// Checks every property of the scenarios of `part`'s cards, and fails with all that broke.
fn check(part: usize) {
    let card = var("VELLUM_EXHAUST_CARD");
    let part = load(part, card.as_deref());
    // One card's scenarios are all in one part, which then has the cores to itself.
    let threads = card.map_or(1, |_| available_parallelism().map_or(4, usize::from));
    let mut failures = duplicate_names(&part.listed);
    for &(name, scenarios) in &part.listed {
        failures.extend(scenario_names::problems(name, scenarios));
    }
    for &(def, scenarios) in &part.generated {
        failures.extend(generated_failures(def, scenarios));
        failures.extend(departing::failures(def, scenarios));
    }
    failures.extend(search_failures(&part.searched, threads));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Declares one test for each part, and [`PARTS`], the numbers of them all.
macro_rules! parts {
    ($($test:ident: $part:literal),* $(,)?) => {
        const PARTS: &[usize] = &[$($part),*];
        $(
            #[test]
            fn $test() {
                checking_positions_once(|| check($part));
            }
        )*
    };
}

parts! {
    part_00: 0, part_01: 1, part_02: 2, part_03: 3, part_04: 4, part_05: 5,
    part_06: 6, part_07: 7, part_08: 8, part_09: 9, part_10: 10, part_11: 11,
    part_12: 12, part_13: 13, part_14: 14, part_15: 15, part_16: 16, part_17: 17,
    part_18: 18, part_19: 19, part_20: 20, part_21: 21, part_22: 22, part_23: 23,
    part_24: 24, part_25: 25, part_26: 26, part_27: 27, part_28: 28, part_29: 29,
    part_30: 30, part_31: 31, part_32: 32, part_33: 33, part_34: 34, part_35: 35,
    part_36: 36, part_37: 37, part_38: 38, part_39: 39, part_40: 40, part_41: 41,
    part_42: 42, part_43: 43, part_44: 44, part_45: 45, part_46: 46, part_47: 47,
    part_48: 48, part_49: 49, part_50: 50, part_51: 51, part_52: 52, part_53: 53,
    part_54: 54, part_55: 55, part_56: 56, part_57: 57, part_58: 58, part_59: 59,
    part_60: 60, part_61: 61, part_62: 62, part_63: 63,
}

/// The parts are numbered from zero without a gap, so that every card is in one of them.
#[test]
fn every_card_is_in_a_part() {
    assert!(PARTS.iter().copied().eq(0..PARTS.len()), "{PARTS:?}");
}
