// Generated from the card store by `just card header`: notes go below the end marker.
//! Eastern Paladin {2}{B}{B}
//! Creature — Phyrexian Zombie Knight, 3/3
//!
//! {B}{B}, {T}: Destroy target green creature.
// End of the generated card header.
// Provisional (unread 679793bbeeed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EasternPaladin
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
