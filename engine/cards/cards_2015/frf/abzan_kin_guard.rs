// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Kin-Guard {3}{G}
//! Creature — Human Warrior, 3/3
//!
//! This creature has lifelink as long as you control a white or black permanent.
// End of the generated card header.
// Provisional (unread b5bd6e434e84, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanKinGuard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLACK)]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
