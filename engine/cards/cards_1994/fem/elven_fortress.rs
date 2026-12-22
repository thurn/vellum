// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Fortress {G}
//! Enchantment
//!
//! {1}{G}: Target blocking creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft c2c1a2aa6a1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
