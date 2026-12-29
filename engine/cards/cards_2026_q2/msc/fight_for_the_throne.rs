// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight for the Throne {1}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. Then it fights target creature an opponent
//! controls. When the creature an opponent controls dies this turn, if you control your commander,
//! you become the monarch.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_YOU_CONTROL: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Commander,
            Filter::Owned(&Players::You),
            Filter::Whose(&Players::You),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

const SECOND_TARGET: Objects = Objects::Target(vellum_card::SpecIx::new(1));

pub static CARD: CardDef = Printed::FightForTheThrone
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                fight(target(), SECOND_TARGET),
                delay_with(1, SECOND_TARGET),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Dies,
                    vellum_card::Subject::Carried(Filter::Any),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .only_if(&COMMANDER_YOU_CONTROL)
        .effect(&become_monarch(you())),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
