// Generated from the card store by `just card header`: notes go below the end marker.
//! Hyalopterous Lemure {4}{B}
//! Creature — Spirit, 4/3
//!
//! {0}: This creature gets -1/-0 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 7f887914fef6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyalopterousLemure
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(-1, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
