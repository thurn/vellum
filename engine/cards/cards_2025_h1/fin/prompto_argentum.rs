// Generated from the card store by `just card header`: notes go below the end marker.
//! Prompto Argentum {1}{R}
//! Legendary Creature — Human Scout, 2/2
//!
//! Haste
//! Selfie Shot — Whenever you cast a noncreature spell, if at least four mana was spent to cast it,
//! create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::ManaSpent(Objects::TriggeredOn),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::PromptoArgentum
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Selfie Shot")])
    .card()
    .creating(&[&TREASURE]);
