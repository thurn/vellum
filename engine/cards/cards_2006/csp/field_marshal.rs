// Generated from the card store by `just card header`: notes go below the end marker.
//! Field Marshal {1}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Other Soldier creatures get +1/+1 and have first strike. (They deal combat damage before
//! creatures without first strike.)
// End of the generated card header.
// Provisional (unread 4605eff1dbd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieldMarshal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
