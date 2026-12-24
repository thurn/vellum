//! What a temporary change gives, and which object an instruction is about.

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};

/// Each card here had a survivor of the kind named beside it until
/// `derive::witness::temporary_openings` played the position its comment describes.
#[test]
fn generated_temporary_changes_leave_no_survivors() {
    assert_no_generated_survivors(&[
        // An opponent's creature with a keyword to lose.
        ("Shadowspear", Kind::ModifyModification),
        ("Shadowspear", Kind::ModifyDuration),
        ("Shadowspear", Kind::EffectObjects),
        ("The Fire Nation Drill", Kind::ModifyModification),
        ("The Fire Nation Drill", Kind::ModifyDuration),
        // Tokens a spell created.
        ("For the Common Good", Kind::ModifyModification),
        ("For the Common Good", Kind::EffectObjects),
        // Another permanent of your own returns to your hand.
        ("Vedalken Mastermind", Kind::EffectObjects),
    ]);
}

/// Each opening alone tells a neighbour of its card apart by what an oracle sees. The other
/// openings are left out, so that none of them can hide the loss of this one.
#[test]
fn generated_temporary_openings_are_visible_to_oracles() {
    for (card, kind, label) in [
        (
            "Ancient Kavu",
            Kind::ModifyModification,
            "become a color after having another",
        ),
        (
            "Wishful Merfolk",
            Kind::ModifyModification,
            "become a creature type after having another",
        ),
        (
            "Phantom Train",
            Kind::ModifyModification,
            "change types with every permanent an enchantment",
        ),
        (
            "Akroan Hoplite",
            Kind::ModifyModification,
            "attack beside a creature the bonus depends on",
        ),
        (
            "Righteousness",
            Kind::ModifyModification,
            "change a creature as it blocks",
        ),
        (
            "Cabal Patriarch",
            Kind::ModifyDuration,
            "act on another permanent",
        ),
        (
            "Horseshoe Crab",
            Kind::EffectObjects,
            "untap the tapped source with its ability",
        ),
        (
            "Skeletal Kathari",
            Kind::EffectObjects,
            "pay to regenerate then sweep",
        ),
        (
            "Blue Elemental Blast",
            Kind::EffectObjects,
            "counter a spell aimed at you",
        ),
        (
            "Ringing Strike Mastery",
            Kind::EffectObjects,
            "help the enchanted creature",
        ),
    ] {
        let plays = generated_for(card).filter(|s| s.name.contains(label));
        let expected = expected(plays.collect());
        assert!(!expected.is_empty(), "{card}: no play {label}");
        assert!(
            mutants(CARDS.get(card).unwrap())
                .into_iter()
                .filter(|m| m.kind == kind)
                .any(|m| killed_as(m.def, &expected, Seen::ByOracles)),
            "{card}: {label} missed {kind:?}"
        );
    }
}

/// "This land becomes an Elemental creature. It's still a land" keeps the creature types the land
/// had (CR 205.1b), so a land that was a Coward tells it from one whose types are replaced.
#[test]
fn a_land_that_stays_a_land_keeps_its_creature_types() {
    let replaced = mutants(CARDS.get("Crawling Barrens").unwrap())
        .into_iter()
        .find(|m| m.neighbour.contains("SetSubtypeWord"))
        .expect("a mutant that replaces the creature types");
    let expected = expected(generated_for("Crawling Barrens").collect());
    assert!(killed_as(replaced.def, &expected, Seen::ByOracles));
}

/// The new positions come after every earlier one, so the numbers that oracle divergences and
/// exporter gaps name do not move.
#[test]
fn temporary_openings_are_numbered_last() {
    for (card, label) in [
        ("Vedalken Mastermind", "act on another permanent"),
        ("Ancient Kavu", "become a color after having another"),
    ] {
        let names: Vec<_> = generated_for(card).map(|s| s.name).collect();
        let first = names
            .iter()
            .position(|name| name.contains(label))
            .unwrap_or_else(|| panic!("{card} plays \"{label}\""));
        assert!(
            names[first..].iter().all(|name| name.contains(label)),
            "{card} plays an earlier opening after \"{label}\": {names:?}"
        );
    }
}
