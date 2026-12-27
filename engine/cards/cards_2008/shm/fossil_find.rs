// Generated from the card store by `just card header`: notes go below the end marker.
//! Fossil Find {R/G}
//! Sorcery
//!
//! Return a card at random from your graveyard to your hand, then reorder your graveyard as you
//! choose.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FossilFind
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_at_random(cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
        return_to_hand(those()),
        Effect::Keyword(&reorder_graveyard(you())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "One of two like cards comes back at random and the other stays under Fossil Find",
    )
    .battlefield(P0, &[Card::Mountain])
    .hand(P0, &[Card::FossilFind])
    .graveyard(P0, &[Card::Island, Card::Island])
    .graveyard(P1, &[Card::Plains])
    .actions(&[
        ME.casts(Card::FossilFind),
        Resolve,
        ME.has(Zone::Hand, Card::Island, 1),
        ME.has(Zone::Graveyard, Card::Island, 1),
        ME.has(Zone::Graveyard, Card::FossilFind, 1),
        THEM.has(Zone::Graveyard, Card::Plains, 1),
    ])];
}
