// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena of Glory
//! Land
//!
//! This land enters tapped unless you control a Mountain.
//! {T}: Add {R}.
//! {R}, {T}, Exert this land: Add {R}{R}. If any of that mana is spent on a creature spell, it
//! gains haste until end of turn. (An exerted permanent won't untap during your next untap step.)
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
        duration: Duration::EndOfTurn,
    }),
};

pub static CARD: CardDef = Printed::ArenaOfGlory
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Mountain),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::mana(
            Cost::of(mana("{R}"), &[CostPart::TAP, CostPart::EXERT]),
            ManaSet::of(ManaColor::Red, 2),
        )
        .spent_only(&HASTE_TO_CREATURES),
    ])
    .card();
