// Generated from the card store by `just card header`: notes go below the end marker.
//! Jack of Hearts, Volatile Hero {1}{R}{R}
//! Legendary Creature — Alien Human Hero, 2/2
//!
//! Flying, haste
//! When Jack of Hearts dies, he deals damage equal to his power to each creature.
//! Power-up — {4}{R}{R}: Discard your hand, then draw three cards. Put two +1/+1 counters on Jack
//! of Hearts. (Activate each power-up ability only once. Reduce the cost by his mana cost if he
//! entered this turn.)
// End of the generated card header.
// Provisional (unread 3cbb3d33d061, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JackOfHeartsVolatileHero
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Power(Objects::This),
        }),
        Ability::activated(Cost::mana(mana("{4}{R}{R}")))
            .power_up()
            .joined(&[vellum_card::Join::Then, vellum_card::Join::Stop])
            .effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                draw(you(), 3),
                add_counters(this(), CounterKind::PlusOne, 2),
            ])),
    ])
    .card();
