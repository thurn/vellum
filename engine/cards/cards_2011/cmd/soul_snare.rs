// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Snare {W}
//! Enchantment
//!
//! {W}, Sacrifice this enchantment: Exile target creature that's attacking you or a planeswalker
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSnare
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AttackingYouOrYourPlaneswalkers,
                ]),
            ))
            .effect(&exile(target())),
    ])
    .card();
