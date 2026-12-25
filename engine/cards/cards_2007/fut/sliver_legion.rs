// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Legion {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 7/7
//!
//! All Sliver creatures get +1/+1 for each other Sliver on the battlefield.
// End of the generated card header.
// Provisional (unread fe4524695044, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliverLegion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Sliver),
                Filter::InZone(Zone::Battlefield),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Sliver),
                Filter::InZone(Zone::Battlefield),
            ])))),
            PtSigns::Plus,
        )],
    })])
    .card();
