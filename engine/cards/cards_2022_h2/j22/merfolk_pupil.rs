// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Pupil {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! When this creature enters, draw a card, then discard a card.
//! {1}{U}, Exile this card from your graveyard: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft f3e023b05d80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkPupil
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(
            mana("{1}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
