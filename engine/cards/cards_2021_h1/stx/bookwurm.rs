// Generated from the card store by `just card header`: notes go below the end marker.
//! Bookwurm {7}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! When this creature enters, you gain 3 life and draw a card.
//! {2}{G}: Put this card from your graveyard into your library third from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bookwurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .in_graveyard()
            .effect(&put_into_library(this(), LibraryPosition::FromTop(3))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
