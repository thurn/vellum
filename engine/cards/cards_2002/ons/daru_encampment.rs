// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Encampment
//! Land
//!
//! {T}: Add {C}.
//! {W}, {T}: Target Soldier creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dae7e15bdcb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruEncampment
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
