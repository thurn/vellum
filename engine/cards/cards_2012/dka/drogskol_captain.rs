// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Captain {1}{W}{U}
//! Creature — Spirit Soldier, 2/2
//!
//! Flying
//! Other Spirit creatures you control get +1/+1 and have hexproof. (They can't be the targets of
//! spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread f882ae5ad2b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrogskolCaptain
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::HEXPROOF),
        ],
    })])
    .card();
