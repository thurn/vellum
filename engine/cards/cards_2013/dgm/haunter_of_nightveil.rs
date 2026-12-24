// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunter of Nightveil {3}{U}{B}
//! Creature — Spirit, 3/4
//!
//! Creatures your opponents control get -1/-0.
// End of the generated card header.
// Provisional (unread 7911a1ee41e0, rulings, ui): `just set debt` says what is left to settle.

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
