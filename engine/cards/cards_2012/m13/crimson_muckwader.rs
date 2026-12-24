// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Muckwader {1}{R}
//! Creature — Lizard, 2/1
//!
//! This creature gets +1/+1 as long as you control a Swamp.
//! {2}{B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread e7e80c1fe26b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonMuckwader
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
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this())),
    ])
    .card();
