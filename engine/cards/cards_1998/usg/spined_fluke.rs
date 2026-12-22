// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Fluke {2}{B}
//! Creature — Worm Horror, 5/1
//!
//! When this creature enters, sacrifice a creature.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 20245079a5b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedFluke
    .abilities(&[
        when_enters(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
