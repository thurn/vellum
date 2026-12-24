// Generated from the card store by `just card header`: notes go below the end marker.
//! Locthwain Gargoyle {1}
//! Artifact Creature — Gargoyle, 0/3
//!
//! {4}: This creature gets +2/+0 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 947d6634bb02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocthwainGargoyle
    .abilities(
        &[Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
