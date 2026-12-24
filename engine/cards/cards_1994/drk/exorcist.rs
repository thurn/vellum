// Generated from the card store by `just card header`: notes go below the end marker.
//! Exorcist {W}{W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}, {T}: Destroy target black creature.
// End of the generated card header.
// Provisional (unread ded44c939f3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exorcist
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
