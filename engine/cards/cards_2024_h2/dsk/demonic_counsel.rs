// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Counsel {1}{B}
//! Sorcery
//!
//! Search your library for a Demon card, reveal it, put it into your hand, then shuffle.
//! Delirium — If there are four or more card types among cards in your graveyard, instead search
//! your library for any card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::DemonicCounsel
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::spell().effect(&if_else(
        DELIRIUM,
        &search(you(), Filter::Any, Found::ToHand),
        &search(you(), Filter::Subtype(Subtype::Demon), Found::RevealToHand),
    ))])
    .card();
