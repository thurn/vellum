// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Spires {3}{W}
//! Creature — Spirit, 2/4
//!
//! Flying
//! Other creatures you control with flying get +0/+1.
// End of the generated card header.
// Provisional (unread deb221932f92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheSpires
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
