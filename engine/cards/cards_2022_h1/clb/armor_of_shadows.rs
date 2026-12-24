// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor of Shadows {B}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains indestructible. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 2099e966e638, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorOfShadows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
