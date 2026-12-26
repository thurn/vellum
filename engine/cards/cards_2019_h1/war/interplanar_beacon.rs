// Generated from the card store by `just card header`: notes go below the end marker.
//! Interplanar Beacon
//! Land
//!
//! Whenever you cast a planeswalker spell, you gain 1 life.
//! {T}: Add {C}.
//! {1}, {T}: Add two mana of different colors. Spend this mana only to cast planeswalker spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InterplanarBeacon
    .abilities(&[
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Types(Types::PLANESWALKER)) },
        )
        .effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::different_colors(2)],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Types(Types::PLANESWALKER),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
