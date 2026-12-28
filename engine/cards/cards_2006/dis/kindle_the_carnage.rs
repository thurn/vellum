// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindle the Carnage {1}{R}{R}
//! Sorcery
//!
//! Discard a card at random. If you do, Kindle the Carnage deals damage equal to that card's mana
//! value to each creature. You may repeat this process any number of times.
// End of the generated card header.

use crate::prelude::*;

const PROCESS: Effect = sequence(&[
    discard_at_random(you(), Amount::Fixed(1)),
    if_then(
        Condition::Did,
        &Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::ManaValue(those()),
        },
    ),
]);

pub static CARD: CardDef = Printed::KindleTheCarnage
    .abilities(&[Ability::spell().effect(&may_repeat(you(), &PROCESS))])
    .card();
