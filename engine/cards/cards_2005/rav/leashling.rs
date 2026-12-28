// Generated from the card store by `just card header`: notes go below the end marker.
//! Leashling {6}
//! Artifact Creature — Dog, 3/3
//!
//! Put a card from your hand on top of your library: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leashling
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::put_on_top(Filter::Any)],
    ))
    .effect(&return_to_hand(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEASHLING: &str = Card::Leashling;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Leashling returns to hand for a card put on top of the library")
                .battlefield(P0, &[LEASHLING])
                .hand(P0, &[Card::Island, Card::Swamp])
                .actions(&[
                    ME.activates(LEASHLING, 0),
                    ME.picks(Card::Swamp),
                    ME.library_top(&[Card::Swamp]),
                    ME.controls(LEASHLING, 1),
                    Resolve,
                    ME.has(Zone::Hand, LEASHLING, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
