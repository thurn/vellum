// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Meditation {1}{R}{W}
//! Enchantment
//!
//! Whenever you gain life, you may pay {2}. If you do, this enchantment deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (unread bafe223ddd98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingMeditation
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &deal_damage_to_any_target(2)),
        ]))])
    .card();
