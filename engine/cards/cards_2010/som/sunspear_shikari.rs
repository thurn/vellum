// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunspear Shikari {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! As long as this creature is equipped, it has first strike and lifelink. (It deals combat damage
//! before creatures without first strike. Damage dealt by it also causes you to gain that much
//! life.)
// End of the generated card header.
// Provisional (unread 856bf96c868f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunspearShikari
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::AddKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
        )],
    })])
    .card();
