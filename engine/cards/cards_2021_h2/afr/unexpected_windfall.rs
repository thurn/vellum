// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Windfall {2}{R}{R}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards and create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::UnexpectedWindfall
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINDFALL: &str = Card::UnexpectedWindfall;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Unexpected Windfall discards as it is cast, then draws two and makes two Treasures",
    )
    .hand(P0, &[WINDFALL, Card::Forest])
    .battlefield(P0, &[Card::Mountain; 4])
    .library(P0, &[Card::Island, Card::Island, Card::Island])
    .actions(&[
        ME.casts(WINDFALL),
        ME.has(Zone::Graveyard, Card::Forest, 1),
        Resolve,
        ME.has(Zone::Hand, Card::Island, 2),
        ME.controls("Treasure Token", 2),
    ])];
}
