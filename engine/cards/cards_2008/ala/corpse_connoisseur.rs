// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Connoisseur {4}{B}
//! Creature — Zombie Wizard, 3/3
//!
//! When this creature enters, you may search your library for a creature card, put that card into
//! your graveyard, then shuffle.
//! Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 7f28d44c6692: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseConnoisseur
    .abilities(&[
        when_enters(&may(
            you(),
            &search(you(), Filter::Types(Types::CREATURE), Found::IntoGraveyard),
        )),
        Ability::unearth(mana("{3}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
