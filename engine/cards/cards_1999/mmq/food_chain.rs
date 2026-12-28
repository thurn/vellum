// Generated from the card store by `just card header`: notes go below the end marker.
//! Food Chain {2}{G}
//! Enchantment
//!
//! Exile a creature you control: Add X mana of any one color, where X is 1 plus the exiled
//! creature's mana value. Spend this mana only to cast creature spells.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoodChain
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[CostPart::exile(
            1,
            Zone::Battlefield,
            creature_you_control(),
        )]),
        &[Term::counted_of_one_color(Amount::Plus(
            1,
            &Amount::ManaValue(Objects::Paid(CostAction::Exile)),
        ))],
    )
    .spent_only(&ManaRestriction {
        cast: creature(),
        from: ZoneSet::ALL,
        also: AlsoPays::Nothing,
        rider: None,
    })])
    .card();
