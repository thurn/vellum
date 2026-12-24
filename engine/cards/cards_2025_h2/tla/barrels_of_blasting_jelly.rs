// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrels of Blasting Jelly {1}
//! Artifact
//!
//! {1}: Add one mana of any color. Activate only once each turn.
//! {5}, {T}, Sacrifice this artifact: It deals 5 damage to target creature.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrelsOfBlastingJelly
    .abilities(&[
        Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1)).once_each_turn(),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
