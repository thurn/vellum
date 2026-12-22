// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinewoods Paladin {4}{G}
//! Creature — Human Knight, 5/4
//!
//! Trample
//! When this creature enters, you gain 3 life.
//! Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft fdc5bd0d1461: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinewoodsPaladin
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::plot(mana("{3}{G}")),
    ])
    .card();
