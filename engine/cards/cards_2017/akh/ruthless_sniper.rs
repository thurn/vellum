// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Sniper {B}
//! Creature — Human Archer, 1/2
//!
//! Whenever you cycle or discard a card, you may pay {1}. If you do, put a -1/-1 counter on target
//! creature.
// End of the generated card header.
// Provisional (unread ac8356ab37fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessSniper
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &add_counters(target(), CounterKind::MinusOne, 1),
            ),
        ]))])
    .card();
