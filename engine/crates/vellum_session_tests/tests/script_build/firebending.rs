//! Each instance of firebending sends mana to the attacking player's pool.

use crate::common::views;
use vellum_cards::names::{FULL_THROTTLE, LOYAL_FIRE_SAGE, MOUNTAIN, SOZINS_COMET};
use vellum_scenario::prelude::{
    DecisionKind, ME, P0, Permanent, Resolve, Scenario, TurnStep, advance_to, stack,
};
use vellum_session::protocol::Side;
use vellum_session::script::{Act, Stream, Subject, Tally};

#[test]
fn both_seats_see_each_firebending_gain_as_kept_until_that_combat_ends() {
    const SAGE: &str = LOYAL_FIRE_SAGE;
    const SCENARIO: Scenario =
        Scenario::new("Printed and granted firebending in successive combats")
            .battlefield(P0, &[MOUNTAIN; 11])
            .permanents(P0, &[Permanent::new(SAGE)])
            .hand(P0, &[SOZINS_COMET, FULL_THROTTLE])
            .actions(&[
                ME.casts(SOZINS_COMET),
                Resolve,
                ME.casts(FULL_THROTTLE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(SAGE),
                ME.chooses(DecisionKind::TriggerOrder, SAGE),
                stack(2),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(SAGE),
                ME.chooses(DecisionKind::TriggerOrder, SAGE),
                stack(2),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                advance_to(1, TurnStep::BeginningOfCombat),
            ]);
    let positions = views(&SCENARIO, |_, _, _| {});
    for (seat, player) in [Side::YOU, Side::OPPONENT].into_iter().enumerate() {
        let mut gains = Vec::new();
        let mut counts = Vec::new();
        for step in positions
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
        {
            match step.act {
                Act::Streak {
                    stream: Stream::Mana { fire: true, .. },
                    from,
                    to,
                    amount,
                    ..
                } => {
                    assert!(matches!(from, Some(Subject::Object { .. })));
                    assert_eq!(to, Subject::Player { player });
                    gains.push(amount);
                }
                Act::Count {
                    tally: Tally::Pool { player: side, mana },
                } => {
                    assert_eq!(side, player);
                    counts.push((mana.red, mana.kept));
                }
                _ => {}
            }
        }
        assert_eq!(gains.len(), 4);
        for pair in gains.as_chunks::<2>().0 {
            assert!(matches!(pair, [1, 5] | [5, 1]));
        }
        assert_eq!(
            counts,
            [
                (gains[0], true),
                (6, true),
                (0, false),
                (gains[2], true),
                (6, true),
                (0, false),
            ]
        );
    }
}

#[test]
fn each_fireball_leaves_its_attacker_even_on_a_stolen_back_face() {
    use vellum_cards::names::{
        ACT_OF_TREASON, DELVER_OF_SECRETS, GRIZZLY_BEARS, INSECTILE_ABERRATION,
    };
    use vellum_scenario::P1;

    const ATTACK: Scenario = Scenario::new("Two attackers gain firebending")
        .battlefield(P0, &[MOUNTAIN; 8])
        .permanents(P0, &[Permanent::new(GRIZZLY_BEARS)])
        .permanents(P1, &[Permanent::new(DELVER_OF_SECRETS).transformed()])
        .hand(P0, &[ACT_OF_TREASON, SOZINS_COMET])
        .actions(&[
            ME.casts(ACT_OF_TREASON),
            ME.targets(INSECTILE_ABERRATION),
            Resolve,
            ME.casts(SOZINS_COMET),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRIZZLY_BEARS),
            ME.attacks_with(INSECTILE_ABERRATION),
            ME.chooses(DecisionKind::TriggerOrder, GRIZZLY_BEARS),
            stack(2),
            Resolve,
            Resolve,
        ]);
    let positions = views(&ATTACK, |_, _, _| {});
    for (seat, player) in [Side::YOU, Side::OPPONENT].into_iter().enumerate() {
        let mut sources = Vec::new();
        for pair in &positions {
            let view = &pair[seat];
            for step in view.script.as_ref().unwrap().beats.iter().flatten() {
                if let Act::Streak {
                    stream: Stream::Mana { fire: true, .. },
                    from: Some(Subject::Object { slot }),
                    to,
                    amount,
                    ..
                } = step.act
                {
                    let source = view.objects.iter().find(|o| o.slot == slot).unwrap();
                    assert_eq!(source.controller, player);
                    assert_eq!(to, Subject::Player { player });
                    assert_eq!(amount, 5);
                    sources.push(source.owner);
                }
            }
        }
        assert_eq!(sources.len(), 2);
        assert!(sources.contains(&Side::YOU) && sources.contains(&Side::OPPONENT));
    }
}
