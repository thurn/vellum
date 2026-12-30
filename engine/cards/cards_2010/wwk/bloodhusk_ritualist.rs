// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodhusk Ritualist {2}{B}
//! Creature — Vampire Shaman, 2/2
//!
//! Multikicker {B} (You may pay an additional {B} any number of times as you cast this spell.)
//! When this creature enters, target opponent discards a card for each time it was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodhuskRitualist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Paid(PaidAmount::TimesKicked),
        })])
    .casting(&[CastingOption::Multikicker(mana("{B}"))])
    .card();
