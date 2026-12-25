// Generated from the card store by `just card header`: notes go below the end marker.
//! Bhaal's Invoker {2}{R}
//! Creature — Dragon Shaman, 4/2
//!
//! Scorching Ray — {8}: This creature deals 4 damage to each opponent.
// End of the generated card header.
// Provisional (unread 1b03ba9a51f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BhaalsInvoker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{8}"))).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(4),
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Scorching Ray")])
    .card();
