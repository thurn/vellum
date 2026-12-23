// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunter of Nightveil {3}{U}{B}
//! Creature — Spirit, 3/4
//!
//! Creatures your opponents control get -1/-0.
// End of the generated card header.
// Phase draft 7911a1ee41e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaunterOfNightveil
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, 0)],
    })])
    .card();
