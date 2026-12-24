// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Geier Reach {3}{R}{R}
//! Creature — Elemental, 3/3
//!
//! This creature gets +1/+1 for each creature your opponents control.
// End of the generated card header.
// Provisional (unread f1fa6bdcd119, rulings, ui): `just set debt` says what is left to settle.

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
