//! Triggers, copies and alternative costs that a generated game tells from their nearest
//! neighbour, and changes that no game can show.

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};

#[test]
fn generated_storm_attack_and_alternative_cost_variants() {
    assert_no_generated_survivors(&[
        ("Stormscale Scion", Kind::TriggerSubject),
        ("Scattershot", Kind::TriggerSubject),
        ("Healing Technique", Kind::TriggerSubject),
        ("Bringer of the Green Dawn", Kind::CastingOption),
        ("Armasaur Guide", Kind::TriggerEvent),
        ("Tilonalli's Knight", Kind::TriggerCondition),
    ]);
}

/// Each opening alone shows its change, so that another opening cannot hide its loss.
#[test]
fn variant_openings_are_visible_to_oracles() {
    for (card, kind, label) in [
        (
            "Stormscale Scion",
            Kind::TriggerSubject,
            "cast an instant above the spell",
        ),
        (
            "Healing Technique",
            Kind::TriggerSubject,
            "cast an instant above the spell",
        ),
        (
            "Bringer of the Green Dawn",
            Kind::CastingOption,
            "cast with exact mana for option 0",
        ),
        (
            "Armasaur Guide",
            Kind::TriggerEvent,
            "attack with exactly 3 matching creatures",
        ),
        (
            "Tilonalli's Knight",
            Kind::TriggerCondition,
            "attack beside the only matching permanent",
        ),
    ] {
        let plays = generated_for(card).filter(|s| s.name.contains(label));
        let expected = expected(plays.collect());
        assert!(
            mutants(CARDS.get(card).unwrap())
                .into_iter()
                .filter(|m| m.kind == kind)
                .any(|m| killed_as(m.def, &expected, Seen::ByOracles)),
            "{card}: {label} missed {kind:?}"
        );
    }
}

/// A change that plays the same in every game is no mutant, and the same change to a card on
/// which it matters still is one.
#[test]
fn changes_that_no_game_can_show_are_no_mutants() {
    let has = |card: &str, neighbour: &str| {
        mutants(CARDS.get(card).unwrap())
            .iter()
            .any(|m| m.neighbour == neighbour)
    };
    for (neighbour, same, differs) in [
        // A copy of a spell with no target has no target to choose again.
        ("new_targets false", "Stormscale Scion", Some("Scattershot")),
        // The first death uses up the turn's one trigger.
        (
            "one per matching object",
            "Scavenger's Talent",
            Some("Camellia, the Seedmiser"),
        ),
        // Miracle's trigger offers the card for the miracle cost alone.
        ("free: true", "Terminus", None),
    ] {
        assert!(!has(same, neighbour), "{same}: {neighbour}");
        if let Some(differs) = differs {
            assert!(has(differs, neighbour), "{differs}: {neighbour}");
        }
    }
}
