//! What the views say about a decayed Zombie: its triggers' words on the stack and its badge.

use vellum_cards::names;
use vellum_scenario::prelude::{
    DecisionKind, ME, P0, Pick, Resolve, Scenario, TurnStep, advance_to,
};
use vellum_session::protocol::{GameEvent, MarkedAbility, StackItem};

use crate::common;

/// The attack trigger says "Decayed", and the delayed sacrifice it makes says what it does.
/// Both seats see both, never a bare picture of the token.
#[test]
fn decayed_sacrifice_says_what_it_does_on_the_stack() {
    const TOKEN: &str = "Zombie Token";
    const SCENARIO: Scenario = Scenario::new("A decayed Zombie attacks")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[names::JADAR_GHOULCALLER_OF_NEPHALIA])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOKEN),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            Resolve,
            advance_to(3, TurnStep::EndOfCombat),
            Resolve,
        ]);
    let views = common::views(&SCENARIO, |_, _, _| {});
    for seat in [0, 1] {
        let said: Vec<_> = views
            .iter()
            .flat_map(|pair| &pair[seat].events)
            .filter_map(|event| match event {
                GameEvent::Ability {
                    item: StackItem::Ability { name, text, .. },
                    ..
                } if name == TOKEN => text.as_deref(),
                _ => None,
            })
            .collect();
        for words in ["Decayed", "Sacrifice it at end of combat."] {
            assert!(
                said.iter().any(|text| text.starts_with(words)),
                "seat {seat} never saw {words:?} in {said:?}"
            );
        }
    }
}

/// A token that prints decayed wears the can't-block badge on both seats' tables.
#[test]
fn decayed_token_wears_the_cant_block_badge() {
    const SCENARIO: Scenario = Scenario::new("A decayed Zombie enters")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[names::JADAR_GHOULCALLER_OF_NEPHALIA])
        .actions(&[advance_to(1, TurnStep::End), Resolve]);
    let views = common::views(&SCENARIO, |_, _, _| {});
    for seat in [0, 1] {
        let badged = views.iter().any(|pair| {
            pair[seat].objects.iter().any(|object| {
                object.name.as_deref() == Some("Zombie Token")
                    && object
                        .ability_changes
                        .iter()
                        .any(|c| c.ability == MarkedAbility::CantBlock && !c.lost)
            })
        });
        assert!(badged, "seat {seat} sees no can't-block badge");
    }
}
