//! Trigger changes that an oracle can observe in generated games.

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};

#[test]
fn generated_trigger_subjects_players_and_repetition() {
    assert_no_generated_survivors(&[
        ("Boros Elite", Kind::TriggerEvent),
        ("Armasaur Guide", Kind::TriggerEvent),
        ("Mandible Justiciar", Kind::TriggerSubject),
        ("Baloth Prime", Kind::TriggerPlayer),
        ("Dromad Purebred", Kind::TriggerSubject),
        ("Soulknife Spy", Kind::TriggerSubject),
        ("Whispering Wizard", Kind::TriggerFrequency),
        ("Student of Ojutai", Kind::TriggerSubject),
        ("Elder Land Wurm", Kind::TriggerSubject),
    ]);
}

#[test]
fn generated_trigger_contrasts_are_visible_to_oracles() {
    // Isolate the contrast so a different opening cannot hide its loss.
    for (card, kind, label) in [
        (
            "Boros Elite",
            Kind::TriggerEvent,
            "attack above the printed count",
        ),
        (
            "Baloth Prime",
            Kind::TriggerPlayer,
            "sacrifice a land targeting itself",
        ),
        (
            "Dromad Purebred",
            Kind::TriggerSubject,
            "deal damage to a different creature",
        ),
        (
            "Soulknife Spy",
            Kind::TriggerSubject,
            "deal combat damage with a different creature",
        ),
        (
            "Whispering Wizard",
            Kind::TriggerFrequency,
            "cast matching spells on successive turns",
        ),
        (
            "Student of Ojutai",
            Kind::TriggerSubject,
            "cast a noncreature artifact",
        ),
        (
            "Elder Land Wurm",
            Kind::TriggerSubject,
            "block another attacker while the source stays back",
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

#[test]
fn generated_trigger_limit_resets_on_the_next_turn() {
    use vellum_scenario::{Action, Assertion, P0, outcome};

    let card = "Whispering Wizard";
    let spirit = CARDS.get(card).unwrap().tokens[0].name;
    let mut plays =
        generated_for(card).filter(|s| s.name.contains("cast matching spells on successive turns"));
    assert!(
        plays.any(|s| {
            let casts = s
                .actions
                .iter()
                .filter(|a| matches!(a, Action::Cast { player: P0, .. }))
                .count();
            casts == 3
                && outcome(&CARDS, s).unwrap().iter().any(|a| {
                    matches!(
                        a,
                        Assertion::Controls { player: P0, card, count: 2 } if *card == spirit
                    )
                })
        }),
        "two casts in one turn and one in the next should create two Spirits"
    );
}
