// Generated from the card store by `just card header`: notes go below the end marker.
//! Coat of Arms {5}
//! Artifact
//!
//! Each creature gets +1/+1 for each other creature on the battlefield that shares at least one
//! creature type with it. (For example, if two Goblin Warriors and a Goblin Shaman are on the
//! battlefield, each gets +2/+2.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature on the battlefield that shares at least one creature type with it": "it"
/// is the creature getting the bonus, which [`Objects::Those`] names.
static ITS_KIN: Amount = Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::SharesCreatureTypeWithObjects(&Objects::Those),
]))));

pub static CARD: CardDef = Printed::CoatOfArms
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature()),
        condition: None,
        modifications: &[Modification::plus_pt_by(&ITS_KIN, &ITS_KIN)],
    })])
    .card();
