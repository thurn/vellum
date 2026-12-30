// Generated from the card store by `just card header`: notes go below the end marker.
//! The Moment {2}
//! Legendary Artifact
//!
//! At the beginning of your upkeep, put a time counter on The Moment.
//! {2}, {T}: Untap target creature you control. It phases out until The Moment leaves the
//! battlefield.
//! {3}, {T}: Destroy each nonland permanent with mana value less than or equal to the number of
//! time counters on The Moment. Then sacrifice The Moment. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::TheMoment
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Time, 1)),
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
                .target(&TargetSpec::permanent(creature_you_control()))
                .effect(&sequence(&[
                    Effect::Untap(target()),
                    phase_out_until_this_leaves(target()),
                ])),
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&sequence(&[
                    destroy(permanents(Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Time)),
                        ),
                    ]))),
                    sacrifice(this()),
                ])),
        ])
        .wordings(&[Wording::of(2)
            .joined(&[Join::StopThen])
            .refers(&[(1, Reference::Name)])])
        .card();
