// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Ritual {1}{B}
//! Instant
//!
//! Add {B}{B}{B}.
//! Threshold — Add {B}{B}{B}{B}{B} instead if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 5b981287b108, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalRitual
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ),
        &add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(5)),
        &add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3)),
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
