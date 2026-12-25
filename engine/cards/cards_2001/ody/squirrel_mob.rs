// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Mob {1}{G}{G}
//! Creature — Squirrel, 2/2
//!
//! This creature gets +1/+1 for each other Squirrel on the battlefield.
// End of the generated card header.
// Provisional (unread 13912f885842, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquirrelMob
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Squirrel),
                Filter::InZone(Zone::Battlefield),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Squirrel),
                Filter::InZone(Zone::Battlefield),
            ])))),
            PtSigns::Plus,
        )],
    })])
    .card();
