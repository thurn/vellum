// Generated from the card store by `just card header`: notes go below the end marker.
//! Piru, the Volatile {2}{R}{R}{W}{W}{B}{B}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying, lifelink
//! At the beginning of your upkeep, sacrifice Piru unless you pay {R}{W}{B}.
//! When Piru dies, it deals 7 damage to each nonlegendary creature.
// End of the generated card header.
// Provisional (unread 82f117747a5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PiruTheVolatile
        .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{R}{W}{B}"))),
            Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                ]))),
                amount: Amount::Fixed(7),
            }),
        ])
        .card();
