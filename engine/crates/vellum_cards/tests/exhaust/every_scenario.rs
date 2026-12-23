//! The search from every card's scenarios, split by card into one test for each part.
//!
//! The generated scenarios grow with the card pool and with what the generator exercises, and a
//! test runs in a process of its own. Each part therefore generates only its own cards' scenarios
//! and searches them on one thread, so that the test runner shares the parts among the cores.

use std::thread::available_parallelism;

use vellum_cards::{CARDS, derive, library};
use vellum_scenario::Scenario;

use super::{bounds, payment, search, var};

/// Scenarios whose search finds a known rules bug too large to fix where it was found, each
/// with the bead that fixes it. The test prints them, and fails once one passes, so the list
/// stays current.
const SKIPPED: &[(&str, &str)] = &[];

/// The part that searches the scenarios of the card `name`: a hash (FNV-1a) of the name, so that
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

/// The scenarios `part` searches: its cards' hand-written and generated ones
/// ([`vellum_cards::derive`]), and the rules library's scenarios of the shared-deck format by the
/// card that has the effect, so that the search also starts from positions with one shared library
/// and graveyard. `card` limits them to one card's.
fn scenarios(part: usize, card: Option<&str>) -> Vec<(&'static str, &'static Scenario)> {
    let mut known = false;
    let mut wanted = |name: &str| {
        let named = card.is_none_or(|card| names_card(card, name));
        known |= named;
        named && part_of(name) == part
    };
    let mut chosen = Vec::new();
    for &(name, scenarios) in vellum_cards::scenarios().iter().chain(payment::scenarios()) {
        if wanted(name) {
            chosen.extend(scenarios.iter().map(|scenario| (name, scenario)));
        }
    }
    for &def in CARDS.cards() {
        if wanted(def.name) {
            chosen.extend(derive::of_card(def).iter().map(|s| (def.name, s)));
        }
    }
    for (name, scenarios) in library::by_card() {
        if wanted(name) {
            let shared = scenarios.iter().filter(|s| s.setup.shared.is_some());
            chosen.extend(shared.map(|scenario| (name, scenario)));
        }
    }
    assert!(known, "no card named {card:?}");
    chosen
}

/// The scenarios searched for the card with the whole name `card`.
pub(super) fn scenarios_of(card: &str) -> Vec<(&'static str, &'static Scenario)> {
    scenarios(part_of(card), Some(card))
}

/// Searches the scenarios of `part`, and fails on every finding [`SKIPPED`] does not list.
fn keeps_the_invariants(part: usize) {
    let card = var("VELLUM_EXHAUST_CARD");
    let scenarios = scenarios(part, card.as_deref());
    // One card's scenarios are all in one part, which then has the cores to itself.
    let threads = card.map_or(1, |_| available_parallelism().map_or(4, usize::from));
    let failures = search(&scenarios, bounds(), threads);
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
    let unexpected: Vec<&str> = failures
        .iter()
        .map(String::as_str)
        .filter(|failure| !SKIPPED.iter().any(|(name, _)| is_of(failure, name)))
        .collect();
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
}

/// Declares one test for each part, and [`PARTS`], the numbers of them all.
macro_rules! parts {
    ($($test:ident: $part:literal),* $(,)?) => {
        const PARTS: &[usize] = &[$($part),*];
        $(
            #[test]
            fn $test() {
                keeps_the_invariants($part);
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
