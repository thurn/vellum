// Generated from the card store by `just card header`: notes go below the end marker.
//! Cankerbloom {1}{G}
//! Creature — Phyrexian Fungus, 3/2
//!
//! {1}, Sacrifice this creature: Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Phase draft e7e51505e007: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cankerbloom
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(&Effect::Proliferate, &[]),
        ]),
    )])
    .card();
