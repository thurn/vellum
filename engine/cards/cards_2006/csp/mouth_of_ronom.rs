// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouth of Ronom
//! Snow Land
//!
//! {T}: Add {C}.
//! {4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature. ({S} can be paid with
//! one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MouthOfRonom
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{S}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        }),
    ])
    .card();
