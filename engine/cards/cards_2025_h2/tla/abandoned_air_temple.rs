// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandoned Air Temple
//! Land
//!
//! This land enters tapped unless you control a basic land.
//! {T}: Add {W}.
//! {3}{W}, {T}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonedAirTemple
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
