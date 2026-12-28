// Generated from the card store by `just card header`: notes go below the end marker.
//! Maester Seymour {2}{G}
//! Legendary Creature — Human Elf Cleric, 1/3
//!
//! At the beginning of combat on your turn, put a number of +1/+1 counters equal to Maester
//! Seymour's power on another target creature you control.
//! {3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you control. (If
//! this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaesterSeymour
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::This),
            }),
        Ability::activated(Cost::mana(mana("{3}{G}{G}"))).effect(&Effect::Monstrosity(
            Amount::AllCounters(&permanents(creature_you_control())),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEYMOUR: &str = Card::MaesterSeymour;

    pub const SCENARIOS: &[Scenario] = &[
        // Counters of every kind on your creatures count, and an opponent's don't.
        Scenario::new("Maester Seymour's monstrosity counts the counters among your creatures")
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2),
                    Permanent::new(Prop::Flier).counters(CounterKind::Oil, 1),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(
                P0,
                &[
                    SEYMOUR,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(SEYMOUR, 1),
                Resolve,
                ME.counters(SEYMOUR, CounterKind::PlusOne, 3),
                ME.monstrous(SEYMOUR, true),
                ME.pt(SEYMOUR, 4, 6),
            ]),
    ];
}
