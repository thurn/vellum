// Generated from the card store by `just card header`: notes go below the end marker.
//! Godhead of Awe {W/U}{W/U}{W/U}{W/U}{W/U}
//! Creature — Spirit Avatar, 4/4
//!
//! Flying
//! Other creatures have base power and toughness 1/1.
// End of the generated card header.
// Provisional (unread 1b29b026d7e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodheadOfAwe
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Fixed(1),
            &Amount::Fixed(1),
        )],
    })])
    .card();
