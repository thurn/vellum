// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Footpad {3}{U}
//! Creature — Human Pirate, 2/2
//!
//! When this creature enters, each opponent sacrifices a permanent of their choice unless they pay
//! {2}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanFootpad
    .abilities(&[when_enters(&each_may_pay(
        Players::EachOpponent,
        Cost::mana(mana("{2}")),
        &sacrifice_chosen(Players::Unpaid, Filter::Any, 1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each of several opponents pays or sacrifices")
                .seats(3)
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .battlefield(P1, &[Card::Island, Card::Island])
                .battlefield(P2, &[Prop::Vanilla])
                .hand(P0, &[Card::RishadanFootpad])
                .actions(&[
                    ME.casts(Card::RishadanFootpad),
                    Resolve,
                    Resolve,
                    THEM.yes(),
                    THEM.controls(Card::Island, 2),
                    Player(P2).has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.controls(Card::RishadanFootpad, 1),
                ]),
        ];
}
