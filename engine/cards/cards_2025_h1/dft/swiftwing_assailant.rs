// Generated from the card store by `just card header`: notes go below the end marker.
//! Swiftwing Assailant {3}{W}
//! Creature — Bird Warrior, 3/3
//!
//! Flying
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — This creature gets +0/+1 and has vigilance.
// End of the generated card header.
// Provisional (unread 2638433c1de4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftwingAssailant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        })),
    ])
    .card();
