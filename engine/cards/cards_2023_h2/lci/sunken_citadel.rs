// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken Citadel
//! Land — Cave
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! {T}: Add two mana of the chosen color. Spend this mana only to activate abilities of land
//! sources.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to activate abilities of land sources."
static LAND_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::LAND)),
    rider: None,
};

pub static CARD: CardDef = Printed::SunkenCitadel
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::mana_of(
            Cost::TAP,
            &[Term {
                kinds: Kinds::Chosen,
                amount: Amount::Fixed(2),
                uniform: false,
            }],
        )
        .spent_only(&LAND_ABILITIES),
    ])
    .card();
