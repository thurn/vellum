// Generated from the card store by `just card header`: notes go below the end marker.
//! Veldrane of Sengir {5}{B}{B}
//! Legendary Creature — Human Rogue, 5/5
//!
//! {1}{B}{B}: Veldrane gets -3/-0 and gains forestwalk until end of turn. (It can't be blocked as
//! long as defending player controls a Forest.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeldraneOfSengir
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}{B}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(-3, 0),
                Modification::AddKeywords(Keywords::FORESTWALK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
