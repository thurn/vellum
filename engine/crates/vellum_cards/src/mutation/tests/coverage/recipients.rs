//! Effects whose recipient or amount shows only once something acts on the difference.

use super::{Kind, assert_no_generated_survivors, generated_for};

/// Each card here had a survivor of the kind named beside it until
/// `derive::witness::apart_openings` played the position its comment describes.
#[test]
fn generated_recipients_and_amounts_told_apart() {
    assert_no_generated_survivors(&[
        // A creature other than the source connives and gets the counter.
        ("Mob Lookout", Kind::EffectObjects),
        ("Scorpion, Seething Striker", Kind::EffectObjects),
        // Only the last card looked at can be taken, and the card below it is drawn and cast.
        ("Web of Life and Destiny", Kind::Amount),
        ("Guru Pathik", Kind::Amount),
        ("Guru Pathik", Kind::EffectPlayers),
        // Two modified creatures deal combat damage to a player.
        ("SP//dr, Piloted by Peni", Kind::Amount),
        ("SP//dr, Piloted by Peni", Kind::EffectPlayers),
        ("SP//dr, Piloted by Peni", Kind::TriggerFrequency),
        // The card their damage exiled is cast.
        ("Araña, Heart of the Spider", Kind::SequenceStep),
        ("Araña, Heart of the Spider", Kind::EffectPlayers),
        ("Araña, Heart of the Spider", Kind::EffectObjects),
        // The creature its trigger untapped attacks.
        ("Spider Manifestation", Kind::EffectObjects),
    ]);
}

/// The new positions come after every earlier one, so the numbers that oracle divergences and
/// exporter gaps name do not move.
#[test]
fn openings_that_tell_recipients_apart_are_numbered_last() {
    for (card, label) in [
        ("Mob Lookout", "another creature connives"),
        ("Web of Life and Destiny", "take the last of 5 cards"),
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
