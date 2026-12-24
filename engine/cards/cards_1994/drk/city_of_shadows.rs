// Generated from the card store by `just card header`: notes go below the end marker.
//! City of Shadows
//! Land
//!
//! {T}, Exile a creature you control: Put a storage counter on this land.
//! {T}: Add {C} for each storage counter on this land.
// End of the generated card header.
// Provisional (unread cb9b318fd689, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CityOfShadows
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::exile(
                1,
                Zone::Battlefield,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ]))
        .effect(&add_counters(this(), CounterKind::Storage, 1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Counters(Objects::This, CounterKind::Storage),
            )],
        ),
    ])
    .card();
