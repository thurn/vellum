// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Daggerdare {1}{G}
//! Creature — Kithkin Soldier, 1/1
//!
//! {G}, {T}: Target attacking creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread cd05e4cc3a3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinDaggerdare
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
