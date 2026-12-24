// Generated from the card store by `just card header`: notes go below the end marker.
//! Arisen Gorgon {1}{B}{B}
//! Creature — Zombie Gorgon, 3/3
//!
//! This creature has deathtouch as long as you control a Liliana planeswalker. (Any amount of
//! damage this deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread e4aaa7ec8635, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArisenGorgon
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Liliana),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
