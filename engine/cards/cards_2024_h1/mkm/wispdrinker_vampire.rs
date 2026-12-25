// Generated from the card store by `just card header`: notes go below the end marker.
//! Wispdrinker Vampire {2}{W}{B}
//! Creature — Vampire Rogue, 2/4
//!
//! Flying
//! Whenever another creature you control with power 2 or less enters, each opponent loses 1 life
//! and you gain 1 life.
//! {5}{W}{B}: Creatures you control with power 2 or less gain deathtouch and lifelink until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::WispdrinkerVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
        Ability::activated(Cost::mana(mana("{5}{W}{B}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_most(2),
            ])),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
