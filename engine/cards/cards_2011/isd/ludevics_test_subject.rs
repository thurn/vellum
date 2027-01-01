// Generated from the card store by `just card header`: notes go below the end marker.
//! Ludevic's Test Subject {1}{U}
//! Creature — Lizard Egg, 0/3
//!
//! Defender
//! {1}{U}: Put a hatchling counter on this creature. Then if there are five or more hatchling
//! counters on it, remove all of them and transform it.
//!
//! Ludevic's Abomination
//! Creature — Lizard Horror, 13/13
//!
//! Trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LudevicsTestSubject,
    PrintedShape::LudevicsTestSubject,
    &[
        Printed::LudevicsTestSubject
            .keywords(Keywords::DEFENDER)
            .abilities(&[
                Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&sequence(&[
                    add_counters(this(), CounterKind::Hatchling, 1),
                    if_then(
                        Condition::Compare(
                            Amount::Counters(Objects::This, CounterKind::Hatchling),
                            Comparison::AtLeast,
                            Amount::Fixed(5),
                        ),
                        &sequence(&[
                            Effect::Counters(CounterEffect::RemoveCounters {
                                objects: Objects::This,
                                kind: Some(CounterKind::Hatchling),
                                count: Amount::Counters(Objects::This, CounterKind::Hatchling),
                                up_to: false,
                            }),
                            transform(this()),
                        ]),
                    ),
                ])),
            ]),
        Printed::LudevicsAbomination.keywords(Keywords::TRAMPLE),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
