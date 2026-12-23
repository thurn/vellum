// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedge Troll {2}{G}
//! Creature — Troll Cleric, 2/2
//!
//! This creature gets +1/+1 as long as you control a Plains.
//! {W}: Regenerate this creature.
// End of the generated card header.
// Phase draft f318337abd5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedgeTroll
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&regenerate(this())),
    ])
    .card();
