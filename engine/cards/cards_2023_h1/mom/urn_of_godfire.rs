// Generated from the card store by `just card header`: notes go below the end marker.
//! Urn of Godfire {1}
//! Artifact
//!
//! {2}: Add one mana of any color.
//! {6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment.
// End of the generated card header.
// Phase draft f58bed0eb557: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrnOfGodfire
    .abilities(&[
        Ability::mana(Cost::mana(mana("{2}")), ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
