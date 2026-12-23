// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelswarm Operator {1}{U}
//! Artifact Creature — Robot Soldier, 1/1
//!
//! Flying
//! {T}: Add {U}. Spend this mana only to cast an artifact spell.
//! {T}: Add {U}{U}. Spend this mana only to activate abilities of artifact sources.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

static ARTIFACT_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
    rider: None,
};

pub static CARD: CardDef = Printed::SteelswarmOperator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ARTIFACT_SPELLS),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Blue, 2)).spent_only(&ARTIFACT_ABILITIES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
