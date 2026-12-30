//! How many objects an effect finds, takes, counts or damages, and which player it reads.

use super::{
    Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};
use crate::CARDS;

/// Each card here had a survivor of the kind named beside it until
/// `derive::witness::told_apart_openings` played the position its comment describes.
#[test]
fn generated_searches_and_counts_told_apart() {
    assert_no_generated_survivors(&[
        // Typecycling finds one of two Forests, and only in its owner's library.
        ("Generous Ent", Kind::Amount),
        ("Generous Ent", Kind::EffectPlayers),
        ("Saber-Tooth Moose-Lion", Kind::Amount),
        ("Saber-Tooth Moose-Lion", Kind::EffectPlayers),
        // Two creatures have mana value X or less.
        ("Chord of Calling", Kind::Amount),
        ("Green Sun's Zenith", Kind::Amount),
        // The library has a card of only one of the kinds the filter names.
        ("Verdant Catacombs", Kind::SearchFilter),
        ("Jeskai Monument", Kind::SearchFilter),
        ("Dragonstorm Forecaster", Kind::SearchFilter),
        // Each player has one more creature than they sacrifice.
        ("Barter in Blood", Kind::Amount),
        // The source starts with three of the counters its ability counts.
        ("Hoarder's Overflow", Kind::Amount),
        ("Hoarder's Overflow", Kind::EffectPlayers),
        // The lands pay for what the trigger offers, and then they cannot.
        ("Subway Train", Kind::Amount),
        ("Subway Train", Kind::SequenceStep),
    ]);
}

/// The damage marked on a creature that survives tells the printed amount from one more and
/// one less, in each way the damage is reached.
#[test]
fn damage_is_told_apart_by_the_creature_that_survives_it() {
    for (card, play) in [
        ("Molten Rebuke", "with mode"),
        ("Arms Dealer", "pay to deal"),
        ("Crimson Manticore", "to an attacker that survives"),
    ] {
        assert_killed_by_plays(card, Kind::Amount, "Amount::Fixed", play);
    }
}

/// The new positions come after every earlier one, so the numbers that oracle divergences and
/// exporter gaps name do not move.
#[test]
fn openings_that_tell_numbers_apart_are_numbered_last() {
    for (card, label) in [
        ("Generous Ent", "search for 1 of several cards"),
        ("Barter in Blood", "of more sacrificed"),
        ("Verdant Catacombs", "with only kind"),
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

/// Asserts that the generated scenarios of `card` whose names contain `play` kill, without the
/// others and counting only what the oracles see, each mutant of `kind` whose description
/// contains `neighbour`.
pub(super) fn assert_killed_by_plays(card: &str, kind: Kind, neighbour: &str, play: &str) {
    let def = CARDS.get(card).expect("regression card has a definition");
    let expected = expected(
        generated_for(card)
            .filter(|scenario| scenario.name.contains(play))
            .collect(),
    );
    assert!(!expected.is_empty(), "{card} has no play \"{play}\"");
    let (killed, survivors): (Vec<_>, Vec<_>) = mutants(def)
        .into_iter()
        .filter(|m| m.kind == kind && m.neighbour.contains(neighbour))
        .partition(|m| killed_as(m.def, &expected, Seen::ByOracles));
    assert!(!killed.is_empty(), "{card}: \"{play}\" kills no {kind:?}");
    assert!(
        survivors.is_empty(),
        "{card}: {kind:?} mutants survive \"{play}\": {:?}",
        survivors.iter().map(|m| &m.neighbour).collect::<Vec<_>>()
    );
}
