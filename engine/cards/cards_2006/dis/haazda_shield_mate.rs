// Generated from the card store by `just card header`: notes go below the end marker.
//! Haazda Shield Mate {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {W}{W}.
//! {W}: The next time a source of your choice would deal damage to you this turn, prevent that
//! damage.
// End of the generated card header.
// Provisional (unread b363dbfca9cf, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::HaazdaShieldMate
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{W}"))),
            Ability::activated(Cost::mana(mana("{W}"))).effect(&prevent_damage(
                Recipients::Players(you()),
                Prevention::NextTime,
                Some(&Filter::Any),
                PreventSide::To,
                false,
            )),
        ])
        .card();
