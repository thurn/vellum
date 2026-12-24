// Generated from the card store by `just card header`: notes go below the end marker.
//! Crag Puca {U/R}{U/R}{U/R}
//! Creature — Shapeshifter, 2/4
//!
//! {U/R}: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 7246b588daea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CragPuca
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/R}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
