// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthing Hulk {6}{G}
//! Creature — Eldrazi Drone, 5/4
//!
//! Devoid (This card has no color.)
//! When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have
//! "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
//! {1}{C}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 7ac34862f6c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::BirthingHulk
    .keywords(Keywords::DEVOID)
    .abilities(&[
        when_enters(&create_tokens(you(), &ELDRAZI_SCION, 2)),
        Ability::activated(Cost::mana(mana("{1}{C}"))).effect(&regenerate(this())),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);
