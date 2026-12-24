// Generated from the card store by `just card header`: notes go below the end marker.
//! Armed Assailant {2}{B}
//! Creature — Human Villain, 1/3
//!
//! Deathtouch
//! As long as this creature is equipped, it gets +2/+0 and has menace. (It can't be blocked except
//! by two or more creatures.)
// End of the generated card header.
// Provisional (unread a704b9037cb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmedAssailant
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .card();
