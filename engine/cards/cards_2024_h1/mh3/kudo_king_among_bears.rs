// Generated from the card store by `just card header`: notes go below the end marker.
//! Kudo, King Among Bears {G}{W}
//! Legendary Creature — Bear, 2/2
//!
//! Other creatures have base power and toughness 2/2 and are Bears in addition to their other
//! types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KudoKingAmongBears
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddSubtype(Subtype::Bear),
        ],
    })])
    .card();
