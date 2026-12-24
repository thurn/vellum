// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointer of Champions {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Target attacking creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 21d89eee7a84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointerOfChampions
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
