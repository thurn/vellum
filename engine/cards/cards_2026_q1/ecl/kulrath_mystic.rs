// Generated from the card store by `just card header`: notes go below the end marker.
//! Kulrath Mystic {2}{U}
//! Creature — Elemental Wizard, 2/4
//!
//! Whenever you cast a spell with mana value 4 or greater, this creature gets +2/+0 and gains
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (unread fbe01bc103d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KulrathMystic
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(4)) },
    )
    .effect(&modify(
        this(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
