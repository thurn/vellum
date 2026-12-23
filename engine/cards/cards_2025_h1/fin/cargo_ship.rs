// Generated from the card store by `just card header`: notes go below the end marker.
//! Cargo Ship {1}{U}
//! Artifact — Vehicle, 2/3
//!
//! Flying, vigilance
//! {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an
//! artifact source.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast an artifact spell or activate an ability of an artifact
/// source."
const FOR_ARTIFACTS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
    rider: None,
};

pub static CARD: CardDef = Printed::CargoShip
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&FOR_ARTIFACTS),
        Ability::crew(1),
    ])
    .card();
