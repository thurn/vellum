// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydraulic Helper {1}{U}
//! Artifact Creature — Robot, 2/3
//!
//! Defender
//! {T}: Add {U}. This mana can't be spent to cast a nonartifact spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_NONARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = Printed::HydraulicHelper
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&NO_NONARTIFACT_SPELLS)
    ])
    .card();
