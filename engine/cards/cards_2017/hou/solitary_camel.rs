// Generated from the card store by `just card header`: notes go below the end marker.
//! Solitary Camel {2}{W}
//! Creature — Camel, 3/2
//!
//! This creature has lifelink as long as you control a Desert or there is a Desert card in your
//! graveyard. (Damage dealt by this creature also causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread b3d6d9e90ce6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolitaryCamel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Any(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Desert),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Desert),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
