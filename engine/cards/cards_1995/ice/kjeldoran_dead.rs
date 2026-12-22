// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Dead {B}
//! Creature — Skeleton, 3/1
//!
//! When this creature enters, sacrifice a creature.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 9bd1d57020bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranDead
    .abilities(&[
        when_enters(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
