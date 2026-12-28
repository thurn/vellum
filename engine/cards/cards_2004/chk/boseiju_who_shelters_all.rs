// Generated from the card store by `just card header`: notes go below the end marker.
//! Boseiju, Who Shelters All
//! Legendary Land
//!
//! Boseiju enters tapped.
//! {T}, Pay 2 life: Add {C}. If that mana is spent on an instant or sorcery spell, that spell can't
//! be countered.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CANT_BE_COUNTERED;

static BOSEIJU_MANA: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::RuleFor {
        spells: instant_or_sorcery(),
        rule: &CANT_BE_COUNTERED,
    }),
};

pub static CARD: CardDef = Printed::BoseijuWhoSheltersAll
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .spent_only(&BOSEIJU_MANA),
    ])
    .card();
