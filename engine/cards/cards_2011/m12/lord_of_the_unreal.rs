// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Unreal {U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Illusion creatures you control get +1/+1 and have hexproof. (They can't be the targets of spells
//! or abilities your opponents control.)
// End of the generated card header.
// Phase draft 5c76081a5126: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfTheUnreal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Illusion),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::HEXPROOF),
        ],
    })])
    .card();
