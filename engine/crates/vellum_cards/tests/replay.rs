//! The scenario trace should describe player actions independently of the slot numbers
//! assigned to cards and of how many times a resolving ability pauses for another answer.

use vellum_cards::names::{
    ARCANE_INVESTIGATOR, FOREST, FROST_BREATH, ISLAND, JOO_DEE_ONE_OF_MANY, MOUNTAIN, PLAINS,
    REDIRECT, SPELLSKITE, SWAMP,
};
use vellum_cards::{CARDS, props::Prop};
use vellum_engine::{DecisionKind, Step, Zone, card::Purpose};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, THEM, TurnStep};
use vellum_scenario::{
    Action, Live, Pick, Scenario, Slots, plays_alike_in_both_layouts, trace_with,
};

#[test]
fn a_retried_resolution_does_not_consume_the_next_fixed_roll() {
    // The first roll asks which card to take and in what order to put the others
    // on the bottom. Neither answer should use the second activation's roll.
    const GAME: Scenario = Scenario::new("A paused roll followed by a draw")
        .rolls(&[20, 1])
        .battlefield(
            P0,
            &[
                ARCANE_INVESTIGATOR,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[PLAINS, SWAMP, FOREST, MOUNTAIN])
        .actions(&[
            ME.activates(ARCANE_INVESTIGATOR, 0),
            Resolve,
            ME.picks(SWAMP),
            ME.picks(PLAINS),
            ME.activates(ARCANE_INVESTIGATOR, 0),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
            ME.has_cards(Zone::Hand, 2),
        ]);
    plays_alike_in_both_layouts(&CARDS, &GAME).unwrap();
    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &GAME, slots).unwrap();
        let rolls: Vec<_> = trace
            .iter()
            .flat_map(|p| p.rolls.iter().map(|r| r.result))
            .collect();
        assert_eq!(rolls, [20, 1]);
    }
}

#[test]
fn choosing_the_target_to_change_never_offers_to_keep_the_first_slot() {
    // Choose the second target by name, even when reversing slots puts it first.
    const GAME: Scenario = Scenario::new("Redirect the second of two targets")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[SPELLSKITE, ISLAND, Prop::Vanilla, Prop::GreenCreature],
        )
        .battlefield(P1, &[ISLAND; 3])
        .hand(P1, &[FROST_BREATH])
        .actions(&[
            THEM.casts(FROST_BREATH),
            THEM.target_count(2),
            THEM.targets(Prop::Vanilla),
            THEM.targets(Prop::GreenCreature),
            ME.activates(SPELLSKITE, 0),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.tapped(SPELLSKITE, 1),
            ME.tapped(Prop::Vanilla, 1),
            ME.tapped(Prop::GreenCreature, 0),
        ]);
    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &GAME, slots).unwrap();
        let change = trace
            .iter()
            .find(|p| p.purpose == Some(Purpose::ChangeTarget))
            .unwrap();
        assert!(change.kept.is_none());
    }
}

#[test]
fn optional_retargeting_keeps_the_original_target_in_the_trace() {
    const GAME: Scenario = Scenario::new("Keep the second target")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND, Prop::Vanilla, Prop::GreenCreature])
        .hand(P0, &[REDIRECT])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, Prop::Flier])
        .hand(P1, &[FROST_BREATH])
        .actions(&[
            THEM.casts(FROST_BREATH),
            THEM.target_count(2),
            THEM.targets(Prop::Vanilla),
            THEM.targets(Prop::GreenCreature),
            ME.casts(REDIRECT),
            Resolve,
            ME.targets(Prop::Flier),
            ME.targets(Prop::GreenCreature),
            Resolve,
            THEM.tapped(Prop::Flier, 1),
            ME.tapped(Prop::GreenCreature, 1),
            ME.tapped(Prop::Vanilla, 0),
        ]);
    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &GAME, slots).unwrap();
        // Resolve can end at the first question. Inspect the positions
        // where the player actually answers the two retargeting prompts.
        let kept: Vec<_> = trace
            .iter()
            .zip(GAME.actions)
            .filter_map(|(position, action)| match (action, position.kept) {
                (
                    Action::Answer {
                        player: P0,
                        kind: DecisionKind::Target,
                        ..
                    },
                    Some(Pick::Card { card }),
                ) => Some(card),
                _ => None,
            })
            .collect();
        assert_eq!(kept, [Prop::Vanilla, Prop::GreenCreature]);
    }
}

#[test]
fn a_script_names_a_token_created_before_the_question_that_offers_it() {
    // Joo Dee copies itself and then asks what to sacrifice. The token takes a slot that
    // held nothing by that name when the ability began to resolve.
    const GAME: Scenario = Scenario::new("Sacrifice Joo Dee or its new copy")
        .battlefield(P0, &[JOO_DEE_ONE_OF_MANY, SWAMP])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND]);
    let mut live = Live::new(&CARDS, &GAME).unwrap();
    for action in [
        ME.activates(JOO_DEE_ONE_OF_MANY, 0),
        Resolve,
        ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
    ] {
        live.position(action).unwrap();
        live.act(action).unwrap();
    }
    let Ok(Step::Decide(d)) = live.position(Action::pass(P0)) else {
        panic!("the ability asks what to sacrifice");
    };
    let named: Vec<_> = live.picks(&d).into_iter().map(|(_, a)| a).collect();
    let copy = ME.picks(JOO_DEE_ONE_OF_MANY);
    assert_eq!(named, [copy, copy]);
}
