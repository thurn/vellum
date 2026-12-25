// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of New Capenna {W}{B}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, you may sacrifice an artifact or creature. When you do, exile target
//! artifact or creature an opponent controls.
//!
//! Holy Frazzle-Cannon
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, put a +1/+1 counter on that creature and each other creature
//! you control that shares a creature type with it.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfNewCapenna,
    PrintedShape::InvasionOfNewCapenna,
    &[
        Printed::InvasionOfNewCapenna.abilities(&[
            Ability::siege(),
            when_enters(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(
                        you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                        ]),
                        1,
                    ),
                ),
                reflexive(Condition::Did, 2),
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                        ]),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ))
                .effect(&exile(target())),
        ]),
        Printed::HolyFrazzleCannon.abilities(&[
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Attacks,
                        vellum_card::Subject::AttachedTo,
                    )
                },
            )
            .effect(&sequence(&[
                add_counters(that_card(), CounterKind::PlusOne, 1),
                add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
                        Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ])),
            Ability::equip(mana("{1}")),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
