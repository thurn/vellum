// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Geier Reach {3}{R}{R}
//! Creature — Elemental, 3/3
//!
//! This creature gets +1/+1 for each creature your opponents control.
// End of the generated card header.
// Phase draft f1fa6bdcd119: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfGeierReach
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
