// Generated from the card store by `just card header`: notes go below the end marker.
//! Crucible of the Spirit Dragon
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a storage counter on this land.
//! {T}, Remove X storage counters from this land: Add X mana in any combination of colors. Spend
//! this mana only to cast Dragon spells or activate abilities of Dragons.
// End of the generated card header.
// Provisional (unread 632b6fe70b23, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrucibleOfTheSpiritDragon
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Storage,
            1,
        )),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_x(CounterKind::Storage)]),
            &[Term::counted_each_of(0b1_1111, Amount::X)],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Dragon),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Dragon)),
            rider: None,
        }),
    ])
    .card();
