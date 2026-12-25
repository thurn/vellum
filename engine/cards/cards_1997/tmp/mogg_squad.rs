// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Squad {1}{R}
//! Creature — Goblin, 3/3
//!
//! This creature gets -1/-1 for each other creature on the battlefield.
// End of the generated card header.
// Provisional (unread a030bc84bb7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggSquad
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
            ])))),
            PtSigns::Minus,
        )],
    })])
    .card();
