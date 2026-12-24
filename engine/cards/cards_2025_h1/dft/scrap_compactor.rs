// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrap Compactor {1}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
//! {6}, {T}, Sacrifice this artifact: Destroy target creature or Vehicle.
// End of the generated card header.
// Provisional (unread b1f4da07bacd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapCompactor
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
