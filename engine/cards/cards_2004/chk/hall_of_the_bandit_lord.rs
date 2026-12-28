// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of the Bandit Lord
//! Legendary Land
//!
//! Hall of the Bandit Lord enters tapped.
//! {T}, Pay 3 life: Add {C}. If that mana is spent on a creature spell, it gains haste.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HASTE_TO_CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Gains {
        spells: creature(),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        duration: Duration::Indefinite,
    }),
};

pub static CARD: CardDef = Printed::HallOfTheBanditLord
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(3)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .spent_only(&HASTE_TO_CREATURES),
    ])
    .card();
