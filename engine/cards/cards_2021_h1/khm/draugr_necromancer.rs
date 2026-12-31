// Generated from the card store by `just card header`: notes go below the end marker.
//! Draugr Necromancer {3}{B}
//! Snow Creature — Zombie Cleric, 4/4
//!
//! If a nontoken creature an opponent controls would die, exile that card with an ice counter on it
//! instead.
//! You may cast spells from among cards in exile your opponents own with ice counters on them, and
//! you may spend mana from snow sources as though it were mana of any color to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nontoken creature an opponent controls" that would die ([CR 700.4]): the replacement
/// is of the move from the battlefield to a graveyard.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
const DYING: Filter = Filter::All(&[
    Filter::InZone(Zone::Battlefield),
    creature(),
    nontoken(),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::DraugrNecromancer
    .abilities(&[
        Ability::replacing(&Replacement::put_into_with_counter(
            &DYING,
            Zone::Graveyard,
            Zone::Exile,
            CounterKind::Ice,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromExile {
                cards: Filter::All(&[
                    Filter::Not(&Filter::Owned(&Players::You)),
                    with_counter(CounterKind::Ice),
                ]),
                snow_as_any_color: true,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
