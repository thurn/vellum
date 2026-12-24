// Generated from the card store by `just card header`: notes go below the end marker.
//! Guerrilla Gorilla {1}{G}
//! Creature — Ape Soldier Hero, 2/2
//!
//! Reach
//! Sacrifice this creature: Destroy target noncreature artifact or noncreature enchantment.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 47a7866e4972, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuerrillaGorilla
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
