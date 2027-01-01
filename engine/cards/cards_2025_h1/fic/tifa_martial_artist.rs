// Generated from the card store by `just card header`: notes go below the end marker.
//! Tifa, Martial Artist {1}{R}{G}{W}
//! Legendary Creature — Human Monk, 4/4
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Whenever one or more creatures you control with power 7 or greater deal combat damage to a
//! player, untap all creatures you control. If it's the first combat phase of your turn, there is
//! an additional combat phase after this phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const STRONG_ONES_DAMAGE_A_PLAYER: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(7),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::TifaMartialArtist
    .abilities(&[
        Ability::MELEE,
        Ability::triggered(&STRONG_ONES_DAMAGE_A_PLAYER).effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            if_then(
                Condition::All(&[
                    Condition::TurnOf(Players::You),
                    Condition::FirstOfTurn(TurnStep::BeginningOfCombat),
                ]),
                &Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ),
        ])),
    ])
    .card();
