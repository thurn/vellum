// Generated from the card store by `just card header`: notes go below the end marker.
//! Trash Bin
//! Artifact — Attraction
//!
//! Visit — Mill two cards, then return a card at random from your graveyard to your hand. (To mill
//! a card, a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrashBin
    .abilities(&[visit(&sequence(&[
        mill(you(), 2),
        choose_at_random(cards_in(Zone::Graveyard, &you(), Filter::Any)),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIN: &str = Card::TrashBin;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Trash Bin mills two, then returns one of them at random")
                .battlefield(P0, &[BIN])
                .library(P0, &[Card::Forest, Card::Plains, Card::Island])
                .visits(P0, 6)
                .actions(&[
                    Resolve,
                    ME.has_cards(Zone::Hand, 1),
                    ME.has_cards(Zone::Graveyard, 1),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
