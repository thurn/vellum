// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscid Lemures {4}{B}
//! Creature — Spirit, 4/3
//!
//! {0}: This creature gets -1/-0 and gains swampwalk until end of turn. (It can't be blocked as
//! long as defending player controls a Swamp.)
// End of the generated card header.
// Provisional (unread 898a04edfe8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViscidLemures
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(-1, 0),
                Modification::AddKeywords(Keywords::SWAMPWALK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
