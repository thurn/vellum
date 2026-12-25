// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Isle Calling {1}{U}
//! Enchantment
//!
//! Whenever you scry, put a verse counter on this enchantment.
//! {4}{U}{U}, Exile this enchantment: Draw a card for each verse counter on this enchantment. If it
//! had seven or more verse counters on it, take an extra turn after this one. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostIsleCalling
    .abilities(&[
        Ability::triggered(&Trigger::scries(Players::You)).effect(&add_counters(
            this(),
            CounterKind::Verse,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{4}{U}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Verse),
            },
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Verse),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                &extra_turn(you()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
