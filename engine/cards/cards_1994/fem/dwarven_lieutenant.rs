// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Lieutenant {R}{R}
//! Creature — Dwarf Soldier, 1/2
//!
//! {1}{R}: Target Dwarf creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread cf1191b48e35, rulings, ui): `just set debt` says what is left to settle.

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
