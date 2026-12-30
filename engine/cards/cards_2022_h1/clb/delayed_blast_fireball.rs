// Generated from the card store by `just card header`: notes go below the end marker.
//! Delayed Blast Fireball {1}{R}{R}
//! Instant
//!
//! Delayed Blast Fireball deals 2 damage to each opponent and each creature they control. If this
//! spell was cast from exile, it deals 5 damage to each opponent and each creature they control
//! instead.
//! Foretell {4}{R}{R} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

const fn blast(amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Both(each_opponent(), permanents(THEIR_CREATURES)),
        amount: Amount::Fixed(amount),
    }
}

pub static CARD: CardDef = Printed::DelayedBlastFireball
    .abilities(&[
        Ability::spell().effect(&if_else(
            Condition::CastFrom(Objects::This, Zone::Exile),
            &blast(5),
            &blast(2),
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{4}{R}{R}"))])
    .card();
