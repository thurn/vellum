// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek, the Spiteful {2}{B}{B}
//! Legendary Creature — Human Warlock, 3/2
//!
//! Other creatures get -1/-1.
// End of the generated card header.
// Provisional (unread 82c94d49e374, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaervekTheSpiteful
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
