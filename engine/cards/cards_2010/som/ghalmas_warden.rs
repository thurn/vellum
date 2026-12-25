// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalma's Warden {3}{W}
//! Creature — Elephant Soldier, 2/4
//!
//! Metalcraft — This creature gets +2/+2 as long as you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 9dd6d9598013, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhalmasWarden
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
