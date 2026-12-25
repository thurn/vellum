// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Missionary {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}, {T}: Prevent all combat damage that would be dealt by target blocked creature this turn.
// End of the generated card header.
// Provisional (unread e43cd939f729, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishMissionary
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocked]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            )),
    ])
    .card();
