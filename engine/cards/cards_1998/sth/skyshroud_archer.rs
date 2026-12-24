// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Archer {G}
//! Creature — Elf Archer, 1/1
//!
//! {T}: Target creature with flying gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread c4fc185a007d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudArcher
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
