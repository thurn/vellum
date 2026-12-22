// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium-Horn Sorcerer {4}{U}{R}
//! Artifact Creature — Minotaur Wizard Sorcerer, 3/6
//!
//! {1}{U}{R}: Return this creature to its owner's hand.
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft d9ad93abe3db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumHornSorcerer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{R}"))).effect(&return_to_hand(this())),
        Ability::cascade(),
    ])
    .card();
