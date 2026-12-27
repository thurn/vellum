// Generated from the card store by `just card header`: notes go below the end marker.
//! Geosurge {R}{R}{R}{R}
//! Sorcery
//!
//! Add {R}{R}{R}{R}{R}{R}{R}. Spend this mana only to cast artifact or creature spells.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS_AND_CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::Geosurge
    .abilities(&[Ability::spell().effect(&add_restricted_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(7),
        &ARTIFACTS_AND_CREATURES,
    ))])
    .card();
