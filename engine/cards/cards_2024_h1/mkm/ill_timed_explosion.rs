// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Timed Explosion {2}{U}{R}
//! Sorcery
//!
//! Draw two cards. Then you may discard two cards. When you do, Ill-Timed Explosion deals X damage
//! to each creature, where X is the greatest mana value among cards discarded this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllTimedExplosion
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 2),
            may(you(), &discard(you(), 2)),
            reflexive_carrying(
                if_you_do(),
                1,
                &Amount::Greatest(Stat::ManaValue, &Objects::Those),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::Carried,
        }),
    ])
    .card();
