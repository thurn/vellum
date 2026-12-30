// Generated from the card store by `just card header`: notes go below the end marker.
//! Farmer Cotton {X}{G}{W}
//! Legendary Creature — Halfling Peasant, 1/1
//!
//! When this creature enters, create X 1/1 white Halfling creature tokens and X Food tokens.
//! (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static HALFLING: CardDef = Token::HalflingToken.card();

pub static CARD: CardDef = Printed::FarmerCotton
    .abilities(&[when_enters(&create_tokens_of_each(
        you(),
        &[&HALFLING, &FOOD],
        Amount::X,
    ))])
    .card()
    .creating(&[&FOOD, &HALFLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Farmer Cotton for X = 2 creates two Halflings and two Foods")
                .hand(P0, &[Card::FarmerCotton])
                .battlefield(
                    P0,
                    &[Card::Forest, Card::Plains, Card::Plains, Card::Plains],
                )
                .actions(&[
                    ME.casts(Card::FarmerCotton),
                    ME.x(2),
                    Resolve,
                    Resolve,
                    ME.controls("Halfling Token", 2),
                    ME.controls("Food Token", 2),
                ]),
        ];
}
