// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlit Sanctum
//! Land
//!
//! {T}: Add {C}.
//! {W}, {T}, Sacrifice a Cleric creature: You gain life equal to the sacrificed creature's
//! toughness.
//! {B}, {T}, Sacrifice a Cleric creature: Target player loses life equal to the sacrificed
//! creature's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CLERIC: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Cleric),
]);

pub static CARD: CardDef = Printed::StarlitSanctum
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::TAP, CostPart::sacrifice(CLERIC)],
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        }),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::TAP, CostPart::sacrifice(CLERIC)],
        ))
        .target(&TargetSpec::player())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();
