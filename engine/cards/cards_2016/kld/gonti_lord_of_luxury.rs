// Generated from the card store by `just card header`: notes go below the end marker.
//! Gonti, Lord of Luxury {2}{B}{B}
//! Legendary Creature — Aetherborn Rogue, 2/3
//!
//! Deathtouch
//! When Gonti enters, look at the top four cards of target opponent's library, exile one of them
//! face down, then put the rest on the bottom of that library in a random order. You may cast that
//! card for as long as it remains exiled, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GontiLordOfLuxury
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&sequence(&[
        dig_face_down(you(), &target_player(), 4, 1),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.any_mana(),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
