// Generated from the card store by `just card header`: notes go below the end marker.
//! Geralf's Messenger {B}{B}{B}
//! Creature — Zombie, 3/2
//!
//! This creature enters tapped.
//! When this creature enters, target opponent loses 2 life.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeralfsMessenger
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&lose_life(target_player(), 2)),
        Ability::undying(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Geralf's Messenger returns from Last Gasp with its undying counter")
                .interaction(&[Card::LastGasp])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::GeralfsMessenger,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::LastGasp])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LastGasp),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::GeralfsMessenger,
                        token: false,
                        power: 4,
                        toughness: 3,
                    }),
                ]),
        ];
}
