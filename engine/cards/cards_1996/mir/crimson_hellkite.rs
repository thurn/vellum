// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Hellkite {6}{R}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! {X}, {T}: This creature deals X damage to target creature. Spend only red mana on X.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[CostPart::TAP, CostPart::SpendOnlyOnX(ManaColor::Red)],
    ))
    .target(&TargetSpec::creature())
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::X,
    })])
    .card();
