// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Lieutenant {R}{R}
//! Creature — Dwarf Soldier, 1/2
//!
//! {1}{R}: Target Dwarf creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft cf1191b48e35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenLieutenant
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dwarf),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
