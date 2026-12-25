// Generated from the card store by `just card header`: notes go below the end marker.
//! Riding the Dilu Horse {2}{G}
//! Sorcery
//!
//! Target creature gets +2/+2 and gains horsemanship. (It can't be blocked except by creatures with
//! horsemanship. This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 7aba06faed94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidingTheDiluHorse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HORSEMANSHIP),
            ],
            Duration::Indefinite,
        ))])
    .card();
