// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora, the Rising Tide {2}{U}
//! Legendary Creature — Merfolk Noble, 3/2
//!
//! When Kiora enters, draw two cards, then discard two cards.
//! Threshold — Whenever Kiora attacks, if there are seven or more cards in your graveyard, you may
//! create Scion of the Deep, a legendary 8/8 blue Octopus creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SCION: CardDef = Token::ScionOfTheDeep.card();

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::KioraTheRisingTide
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 2)])),
        whenever_attacks(&may(you(), &create_tokens(you(), &SCION, 1))).only_if(&THRESHOLD),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card()
    .creating(&[&SCION]);
