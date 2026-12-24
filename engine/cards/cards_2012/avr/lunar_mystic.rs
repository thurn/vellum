// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Mystic {2}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Whenever you cast an instant spell, you may pay {1}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 8f149ec58422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarMystic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Types(Types::INSTANT))).effect(
            &sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &draw(you(), 1)),
            ]),
        ),
    ])
    .card();
