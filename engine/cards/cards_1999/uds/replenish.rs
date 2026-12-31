// Generated from the card store by `just card header`: notes go below the end marker.
//! Replenish {3}{W}
//! Sorcery
//!
//! Return all enchantment cards from your graveyard to the battlefield. (Auras with nothing to
//! enchant remain in your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Replenish
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::Types(Types::ENCHANTMENT),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Replenish leaves Divine Favor in the graveyard with no creature to enchant",
    )
    .interaction(&[Card::DivineFavor])
    .battlefield(P0, &[Card::Plains; 4])
    .hand(P0, &[Card::Replenish])
    .graveyard(P0, &[Card::DivineFavor])
    .actions(&[
        ME.casts(Card::Replenish),
        Resolve,
        ME.has(Zone::Graveyard, Card::DivineFavor, 1),
        ME.life(20),
    ])];
}
