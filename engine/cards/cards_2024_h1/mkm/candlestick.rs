// Generated from the card store by `just card header`: notes go below the end marker.
//! Candlestick {U}
//! Artifact — Clue Equipment
//!
//! Equipped creature gets +1/+1 and has "Whenever this creature attacks, surveil 2." (Look at the
//! top two cards of your library, then put any number of them into your graveyard and the rest on
//! top of your library in any order.)
//! {2}, Sacrifice this Equipment: Draw a card.
//! Equip {2}
// End of the generated card header.
// Phase draft b31aba8caeff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Candlestick
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&surveil(you(), 2))])
    .card();
