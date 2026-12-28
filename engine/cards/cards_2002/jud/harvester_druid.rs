// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvester Druid {1}{G}
//! Creature — Human Druid, 1/1
//!
//! {T}: Add one mana of any color that a land you control could produce.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);
static TERMS: [Term; 1] = [Term::colors_could_produce(&LAND_YOU_CONTROL)];

pub static CARD: CardDef = Printed::HarvesterDruid
    .abilities(&[Ability::mana_of(Cost::TAP, &TERMS)])
    .card();
