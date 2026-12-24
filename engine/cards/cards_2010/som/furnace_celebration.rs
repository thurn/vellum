// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Celebration {1}{R}{R}
//! Enchantment
//!
//! Whenever you sacrifice another permanent, you may pay {2}. If you do, this enchantment deals 2
//! damage to any target.
// End of the generated card header.
// Provisional (unread 6e0a23095e5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceCelebration
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &deal_damage_to_any_target(2)),
    ]))])
    .card();
