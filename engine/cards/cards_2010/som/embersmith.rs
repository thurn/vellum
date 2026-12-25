// Generated from the card store by `just card header`: notes go below the end marker.
//! Embersmith {1}{R}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may pay {1}. If you do, this creature deals 1 damage to
//! any target.
// End of the generated card header.
// Provisional (unread 3aa77f2d7faf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Embersmith
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &deal_damage_to_any_target(1)),
    ]))])
    .card();
