// Generated from the card store by `just card header`: notes go below the end marker.
//! Prized Elephant {3}{W}
//! Creature — Elephant, 3/3
//!
//! This creature gets +1/+1 as long as you control a Forest.
//! {G}: This creature gains trample until end of turn. (It can deal excess combat damage to the
//! player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft 95c4c84f2583: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrizedElephant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
