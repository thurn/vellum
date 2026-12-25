// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Kamigawa {3}{U}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, tap target artifact or creature an opponent controls and put a stun
//! counter on it. (If a permanent with a stun counter would become untapped, remove one from it
//! instead.)
//!
//! Rooftop Saboteurs
//! Creature — Moonfolk Ninja, 2/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player or battle, draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifact or creature an opponent controls".
const TAPPED: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::EachOpponent),
    ]),
    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
]);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfKamigawa,
    PrintedShape::InvasionOfKamigawa,
    &[
        Printed::InvasionOfKamigawa.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(TargetKind::Permanent, TAPPED))
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    add_counters(target(), CounterKind::Stun, 1),
                ])),
        ]),
        Printed::RooftopSaboteurs
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
                    .effect(&draw(you(), 1)),
            ]),
    ],
);
