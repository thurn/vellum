// Generated from the card store by `just card header`: notes go below the end marker.
//! Caligo Skin-Witch {1}{B}
//! Creature — Human Wizard, 1/3
//!
//! Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
//! When this creature enters, if it was kicked, each opponent discards two cards.
// End of the generated card header.
// Provisional (unread f0c505b33ac6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaligoSkinWitch
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&discard(each_opponent(), 2))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
