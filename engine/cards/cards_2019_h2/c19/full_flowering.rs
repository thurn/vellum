// Generated from the card store by `just card header`: notes go below the end marker.
//! Full Flowering {X}{X}{G}
//! Sorcery
//!
//! Populate X times. (To populate, create a token that's a copy of a creature token you control. Do
//! this X times.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FullFlowering
    .abilities(&[Ability::spell().effect(&do_times(&Amount::X, &populate()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::FullFlowering;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Full Flowering with X of 2 makes two copies of a Saproling")
                .interaction(&[Card::Sprout])
                .hand(P0, &[Card::Sprout, CARD_NAME])
                .battlefield(P0, &[Card::Forest; 6])
                .actions(&[
                    ME.casts(Card::Sprout),
                    Resolve,
                    ME.casts(CARD_NAME),
                    ME.x(2),
                    Resolve,
                    ME.controls("Saproling Token", 3),
                ]),
        ];
}
