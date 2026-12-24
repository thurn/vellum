// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave-Shell Scarab {2}{B}{G}{G}
//! Creature — Insect, 4/4
//!
//! {1}, Sacrifice this creature: Draw a card.
//! Dredge 1 (If you would draw a card, you may mill a card instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 61f4caca5a75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveShellScarab
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::replacing(&Replacement::dredge(1)),
    ])
    .card();
