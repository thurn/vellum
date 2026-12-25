// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri's Brigade {2}{G}{G}
//! Creature — Elf Warrior, 4/4
//!
//! Metalcraft — As long as you control three or more artifacts, this creature gets +4/+4 and has
//! trample.
// End of the generated card header.
// Provisional (unread 2798cd5cab6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzurisBrigade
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
        modifications: &[
            Modification::ModifyPt(4, 4),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
