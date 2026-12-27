// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Oil {2}{B}{B}
//! Enchantment
//!
//! This enchantment enters with seven hour counters on it.
//! At the beginning of your draw step, draw an additional card and remove two hour counters from
//! this enchantment.
//! Your maximum hand size is equal to the number of hour counters on this enchantment.
//! Whenever you discard a card, you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightOil
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Hour,
            &Amount::Fixed(7),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            remove_counters(this(), CounterKind::Hour, 2),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::SetTo(&Amount::Counters(
                Objects::This,
                CounterKind::Hour,
            ))),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::discards(Players::You)).effect(&lose_life(you(), 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
        Wording::of(3).says_you(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
