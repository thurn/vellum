//! "It can't be regenerated", and what a target filter refuses.

use super::{Kind, numbers::assert_killed_by_plays};

/// A destroy effect that lets its target regenerate, against one that does not, where the
/// target has a regeneration shield. Each play named here is enough alone, without the
/// positions that cast Death Ward or Reknit first.
#[test]
fn a_shielded_target_shows_whether_it_can_be_regenerated() {
    for (card, play) in [
        // The cost takes another permanent, or the trigger waits for another spell.
        ("Dust Bowl", "destroy a shielded permanent"),
        ("Attrition", "destroy a shielded permanent"),
        ("Keldon Arsonist", "destroy a shielded permanent"),
        // The target attacks.
        ("Rebuke", "destroy a shielded attacker"),
        ("Kill Shot", "destroy a shielded attacker"),
    ] {
        assert_killed_by_plays(card, Kind::Regeneration, "", play);
    }
}

/// Each position holds an object that only the changed filter treats differently.
#[test]
fn objects_a_changed_filter_alone_takes_or_refuses() {
    for (card, neighbour, play) in [
        // A weaker attacking creature that is no artifact.
        (
            "Blade Instructor",
            "filter part 0 filter types",
            "mentor a weaker creature",
        ),
        // Only an object of one color, which "multicolored" refuses.
        (
            "Psychotic Fury",
            "Filter::Colored",
            "against an object of one color",
        ),
    ] {
        assert_killed_by_plays(card, Kind::TargetFilter, neighbour, play);
    }
}
