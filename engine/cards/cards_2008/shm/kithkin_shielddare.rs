// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Shielddare {1}{W}
//! Creature — Kithkin Soldier, 1/1
//!
//! {W}, {T}: Target blocking creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread eb243905647e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinShielddare
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
