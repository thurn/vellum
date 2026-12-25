// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Oracles
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {T}: Put a +1/+1 counter on target creature. Activate only as a sorcery and only if you've cast
//! an instant or sorcery spell this turn.
// End of the generated card header.
// Provisional (unread ce6c6c41c8ef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallOfOracles
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
