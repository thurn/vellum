// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Fortress {G}
//! Enchantment
//!
//! {1}{G}: Target blocking creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c2c1a2aa6a1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenFortress
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
