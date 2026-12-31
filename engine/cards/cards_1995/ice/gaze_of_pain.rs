// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of Pain {1}{B}
//! Sorcery
//!
//! Until end of turn, whenever a creature you control attacks and isn't blocked, you may choose to
//! have it deal damage equal to its power to a target creature. If you do, it assigns no combat
//! damage this turn.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GazeOfPain
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::AttacksAndIsntBlocked,
                Subject::A(creature_you_control()),
            )
            .until(Duration::EndOfTurn),
        )
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &damage_from(
                    that_card(),
                    &const { Recipients::Permanents(target()) },
                    Amount::Power(that_card()),
                ),
            ),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(that_card(), Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAZE: &str = Card::GazeOfPain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gaze of Pain lets an unblocked attacker deal its damage to a creature")
            .hand(P0, &[GAZE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
            .permanents(P1, &[Permanent::new(Prop::Flier).tapped()])
            .actions(&[
                ME.casts(GAZE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                ME.targets(Prop::Flier),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.life(20),
            ]),
        Scenario::new("Gaze of Pain leaves combat damage alone when the player declines")
            .hand(P0, &[GAZE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
            .permanents(P1, &[Permanent::new(Prop::Flier).tapped()])
            .actions(&[
                ME.casts(GAZE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                ME.targets(Prop::Flier),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::Flier, 0),
                THEM.life(18),
            ]),
    ];
}
