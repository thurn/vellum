// Generated from the card store by `just card header`: notes go below the end marker.
//! Nobilis of War {R/W}{R/W}{R/W}{R/W}{R/W}
//! Creature — Spirit Avatar, 3/4
//!
//! Flying
//! Attacking creatures you control get +2/+0.
// End of the generated card header.
// Provisional (unread 9452e767c89b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NobilisOfWar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
