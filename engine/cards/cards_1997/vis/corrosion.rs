// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosion {1}{B}{R}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your upkeep, put a rust counter on each artifact target opponent controls.
//! Then destroy each artifact with mana value less than or equal to the number of rust counters on
//! it. Artifacts destroyed this way can't be regenerated.
//! When this enchantment leaves the battlefield, remove all rust counters from all permanents.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EVERY_PERMANENT: Objects = permanents(Filter::Any);

pub static CARD: CardDef = Printed::Corrosion
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                add_counters(
                    permanents_controlled_by(&target_player(), Filter::Types(Types::ARTIFACT)),
                    CounterKind::Rust,
                    1,
                ),
                destroy_without_regeneration(permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::OwnCounters(CounterKind::Rust),
                    ),
                ]))),
            ])),
        Ability::triggered(&Trigger::LEAVES).effect(&remove_all_counters_of_kind(
            &EVERY_PERMANENT,
            CounterKind::Rust,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CORROSION: &str = Card::Corrosion;
    const FREE: &str = Card::Ornithopter;
    const ONE: &str = Prop::Artifact;
    const TWO: &str = Card::HowlingMine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It destroys what has enough rust and any artifact with mana value 0")
            .interaction(&[TWO])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[CORROSION, FREE, TWO])
            .battlefield(P1, &[FREE, ONE, TWO])
            .actions(&[
                // The cumulative upkeep goes on the stack first, so it resolves last.
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: CORROSION,
                        ability: 0,
                    },
                ),
                Resolve,
                // Your own artifact with mana value 0 needs no counter.
                ME.has(Zone::Graveyard, FREE, 1),
                ME.controls(TWO, 1),
                ME.counters(TWO, CounterKind::Rust, 0),
                THEM.has(Zone::Graveyard, FREE, 1),
                THEM.has(Zone::Graveyard, ONE, 1),
                THEM.counters(TWO, CounterKind::Rust, 1),
            ]),
        Scenario::new("Every rust counter goes when it leaves the battlefield")
            .interaction(&[Card::Disenchant, TWO])
            .battlefield(P0, &[CORROSION, Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(TWO).counters(CounterKind::Rust, 1)])
            .permanents(P1, &[Permanent::new(TWO).counters(CounterKind::Rust, 1)])
            .hand(P0, &[Card::Disenchant])
            .actions(&[
                ME.casts(Card::Disenchant),
                ME.targets(CORROSION),
                Resolve,
                Resolve,
                ME.counters(TWO, CounterKind::Rust, 0),
                THEM.counters(TWO, CounterKind::Rust, 0),
            ]),
    ];
}
