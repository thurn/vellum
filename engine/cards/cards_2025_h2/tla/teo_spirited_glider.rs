// Generated from the card store by `just card header`: notes go below the end marker.
//! Teo, Spirited Glider {3}{U}
//! Legendary Creature — Human Pilot Ally, 1/4
//!
//! Flying
//! Whenever one or more creatures you control with flying attack, draw a card, then discard a card.
//! When you discard a nonland card this way, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The nonland card the attack ability discarded, if it was one.
const NONLAND_DISCARDED: Objects =
    Objects::Matching(&Objects::Those, Filter::Not(&Filter::Types(Types::LAND)));

pub static CARD: CardDef = Printed::TeoSpiritedGlider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
            Declared::ANY,
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            reflexive(
                Condition::Compare(
                    Amount::Count(&NONLAND_DISCARDED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                1,
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
