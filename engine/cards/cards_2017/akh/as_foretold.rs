// Generated from the card store by `just card header`: notes go below the end marker.
//! As Foretold {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, put a time counter on this enchantment.
//! Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast with mana
//! value X or less, where X is the number of time counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "a spell you cast with mana value X or less, where X is the number of time counters".
const UP_TO_ITS_TIME_COUNTERS: Filter = Filter::Stat {
    stat: Stat::ManaValue,
    cmp: Comparison::AtMost,
    value: StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Time)),
};

pub static CARD: CardDef =
    Printed::AsForetold
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Time, 1)),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::AlternativeCost {
                    spells: UP_TO_ITS_TIME_COUNTERS,
                    from: None,
                    cost: Some(ManaCost::NONE),
                    parts: &[],
                    nth: None,
                    own_turn: false,
                    once_each_turn: true,
                },
                when: When::AsUsual,
            }),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AS_FORETOLD: &str = Card::AsForetold;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One spell each turn is free up to its time counters")
                .interaction(&[BOLT])
                .permanents(
                    P0,
                    &[Permanent::new(AS_FORETOLD).counters(CounterKind::Time, 1)],
                )
                .hand(P0, &[BOLT, BOLT])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: BOLT,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE.with_keyed(2),
                    },
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.has(Zone::Hand, BOLT, 1),
                ]),
        ];
}
