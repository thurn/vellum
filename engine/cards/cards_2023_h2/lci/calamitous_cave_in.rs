// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamitous Cave-In {3}{R}
//! Sorcery
//!
//! Calamitous Cave-In deals X damage to each creature and each planeswalker, where X is the number
//! of Caves you control plus the number of Cave cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAVES: Amount = Amount::Sum(
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Cave),
        yours(),
    ]))),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Cave),
    )),
);

pub static CARD: CardDef = Printed::CalamitousCaveIn
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::AnyOf(&[
            creature(),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        amount: CAVES,
    })])
    .card();
