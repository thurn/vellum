// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrow Naughty {1}{B}
//! Creature — Faerie, 1/3
//!
//! Flying
//! This creature has lifelink as long as you control another Faerie.
//! {2}{B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 1cd4367c72b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrowNaughty
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Faerie),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
