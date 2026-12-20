// Generated from the card store by `just card header`: notes go below the end marker.
//! Haywire Mite {1}
//! Artifact Creature — Insect, 1/1
//!
//! When this creature dies, you gain 2 life.
//! {G}, Sacrifice this creature: Exile target noncreature artifact or noncreature enchantment.
// End of the generated card header.
// Phase draft a01b8f7f0bfb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaywireMite
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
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
            .effect(&exile(target())),
    ])
    .card();
