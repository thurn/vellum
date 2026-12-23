// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbender Scavengers {W}{B}
//! Creature — Human Rogue, 1/1
//!
//! Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
//! When this creature dies, you may exile it. When you do, return target creature card with mana
//! value less than or equal to this creature's power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SandbenderScavengers
        .abilities(
            &[
                Ability::triggered(
                    &const {
                        Trigger::sacrifices(
                            Players::You,
                            vellum_card::Subject::Another(Filter::Any),
                        )
                    },
                )
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
                Ability::triggered(&Trigger::DIES).effect(&sequence(&[
                    may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
                    reflexive(Condition::Did, 2),
                ])),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::graveyard_card(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
                    ])))
                    .effect(&return_to_battlefield(target())),
            ],
        )
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCAVENGERS: &str = Card::SandbenderScavengers;
    /// Mana value 2.
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "Use Sandbender Scavengers's power as it last existed on the battlefield". A
        // 2/2 by its counter, the dead Scavengers returns a creature card of mana value 2.
        Scenario::new("dies with power 2, is exiled and returns a mana value 2 creature")
            .interaction(&[Card::LightningBolt])
            .permanents(
                P0,
                &[Permanent::new(SCAVENGERS).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(SCAVENGERS),
                Resolve,
                Resolve,
                ME.yes(),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, SCAVENGERS, 1),
            ]),
    ];
}
