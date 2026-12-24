// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Changeling {1}{B}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 42034ccb452a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
