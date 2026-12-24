// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedge Troll {2}{R}
//! Creature — Troll, 2/2
//!
//! This creature gets +1/+1 as long as you control a Swamp.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 73595653e178, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SedgeTroll
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
