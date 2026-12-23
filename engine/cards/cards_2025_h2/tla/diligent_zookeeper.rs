// Generated from the card store by `just card header`: notes go below the end marker.
//! Diligent Zookeeper {3}{G}
//! Creature — Human Citizen Ally, 4/4
//!
//! Each non-Human creature you control gets +1/+1 for each of its creature types, to a maximum of
//! 10.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const ITS_CREATURE_TYPES: Amount = Amount::AtMost(10, &Amount::CreatureTypesOf(Objects::Those));

pub static CARD: CardDef = Printed::DiligentZookeeper
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Not(&Filter::Subtype(Subtype::Human)),
            creature(),
            yours(),
        ])),
        condition: None,
        modifications: &[Modification::plus_pt_by(
            &ITS_CREATURE_TYPES,
            &ITS_CREATURE_TYPES,
        )],
    })])
    .card();
