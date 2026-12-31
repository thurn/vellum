// Generated from the card store by `just card header`: notes go below the end marker.
//! Clifftop Retreat
//! Land
//!
//! This land enters tapped unless you control a Mountain or a Plains.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread 00597f8de3b1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClifftopRetreat
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Plains),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Clifftop Retreat enters untapped beside a dual land with a named type")
                .interaction(&[Card::Scrubland])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Scrubland])
                .hand(P0, &[Card::ClifftopRetreat])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::PlayLand {
                        player: P0,
                        card: Card::ClifftopRetreat,
                    },
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::ClifftopRetreat,
                        count: 0,
                    }),
                ]),
        ];
}
