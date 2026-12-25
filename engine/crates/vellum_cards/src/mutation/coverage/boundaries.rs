//! Games on both sides of a trigger condition's number, and near misses of a trigger's subject.

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};

/// Each opening alone tells one of its card's neighbours apart by what an oracle sees. The
/// other openings are left out, so that none of them can hide the loss of this one.
#[test]
fn generated_boundary_openings_are_visible_to_oracles() {
    for (card, kind, label) in [
        (
            "Akroan Skyguard",
            Kind::TriggerSubject,
            "with a second target",
        ),
        (
            "Akroan Skyguard",
            Kind::TriggerSubject,
            "targets another creature",
        ),
        (
            "Young Wolf",
            Kind::TriggerCondition,
            "source with a counter on it",
        ),
        (
            "Kitchen Finks",
            Kind::TriggerCondition,
            "source with a counter on it",
        ),
        (
            "Aquastrand Spider",
            Kind::TriggerCondition,
            "with 0 counters on the source",
        ),
        (
            "Aquastrand Spider",
            Kind::TriggerCondition,
            "with 1 counters on the source",
        ),
        (
            "Keldon Marauders",
            Kind::TriggerCondition,
            "upkeep with no counters",
        ),
        (
            "Grenzo's Cutthroat",
            Kind::TriggerPlayer,
            "attack the player with less life",
        ),
        (
            "Enterprising Scallywag",
            Kind::TriggerCondition,
            "lose a creature of your own",
        ),
        (
            "Scorpion, Seething Striker",
            Kind::TriggerCondition,
            "lose a creature of your own",
        ),
        (
            "Anti-Venom, Horrifying Healer",
            Kind::TriggerSubject,
            "another creature after the source",
        ),
        (
            "Defiant Stand",
            Kind::AbilityCondition,
            "cast while the opponent attacks",
        ),
        (
            "Defiant Stand",
            Kind::AbilityCondition,
            "attack and be unable to cast",
        ),
        (
            "Snuff Out",
            Kind::AbilityCondition,
            "controlling 0 matching lands",
        ),
        (
            "Snuff Out",
            Kind::AbilityCondition,
            "controlling 1 matching lands",
        ),
        (
            "Elder Mastery",
            Kind::TriggerSubject,
            "hit a player while attached",
        ),
        (
            "Soulknife Spy",
            Kind::TriggerSubject,
            "while another creature hits",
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

#[test]
fn generated_boundaries_leave_no_survivors() {
    assert_no_generated_survivors(&[
        ("Akroan Skyguard", Kind::TriggerSubject),
        ("Young Wolf", Kind::TriggerCondition),
        ("Kitchen Finks", Kind::TriggerCondition),
        ("Aquastrand Spider", Kind::TriggerCondition),
        ("Keldon Marauders", Kind::TriggerCondition),
        ("Grenzo's Cutthroat", Kind::TriggerPlayer),
        ("Scorpion, Seething Striker", Kind::TriggerCondition),
        ("Anti-Venom, Horrifying Healer", Kind::TriggerSubject),
        ("Snuff Out", Kind::AbilityCondition),
        ("Defiant Stand", Kind::AbilityCondition),
    ]);
}

/// A cycled card is never the permanent that listens for "another card", so dropping "another"
/// changes no game. "This card" would never trigger, and the card check refuses it for a
/// permanent. The neighbour is "another creature card", which cycling a land tells apart.
#[test]
fn cycling_another_card_has_a_neighbour_a_game_can_show() {
    let def = CARDS.get("Drannith Healer").unwrap();
    let subjects: Vec<_> = mutants(def)
        .into_iter()
        .filter(|m| m.kind == Kind::TriggerSubject)
        .map(|m| m.neighbour)
        .collect();
    assert_eq!(subjects, ["filter creatures"]);
    assert_no_generated_survivors(&[("Drannith Healer", Kind::TriggerSubject)]);
}
