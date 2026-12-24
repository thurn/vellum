// Generated from the card store by `just card header`: notes go below the end marker.
//! Coeurl {1}{W}
//! Creature — Cat Beast, 2/2
//!
//! {1}{W}, {T}: Tap target nonenchantment creature.
// End of the generated card header.
// Provisional (unread babe163a164c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Coeurl
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
