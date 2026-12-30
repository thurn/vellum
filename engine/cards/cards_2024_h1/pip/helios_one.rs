// Generated from the card store by `just card header`: notes go below the end marker.
//! HELIOS One
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: You get {E} (an energy counter).
//! {3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::HeliosOne
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
                .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
            Ability::activated(Cost::of(
                mana("{3}"),
                &[
                    CostPart::TAP,
                    CostPart::PayCountersX(CounterKind::Energy),
                    CostPart::SACRIFICE,
                ],
            ))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_is_x(),
            ])))
            .effect(&destroy(target())),
        ])
        .card();
