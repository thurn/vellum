// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardbert, Warrior of Darkness {1}{W}{B}
//! Legendary Creature — Spirit Warrior, 2/2
//!
//! Whenever you cast a white spell, put a +1/+1 counter on each legendary creature you control.
//! They gain vigilance until end of turn.
//! Whenever you cast a black spell, put a +1/+1 counter on each legendary creature you control.
//! They gain menace until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ArdbertWarriorOfDarkness
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
                .effect(&sequence(&[
                    add_counters(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ])),
                        CounterKind::PlusOne,
                        1,
                    ),
                    modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ])),
                        &[Modification::AddKeywords(Keywords::VIGILANCE)],
                        Duration::EndOfTurn,
                    ),
                ])),
            Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
                .effect(&sequence(&[
                    add_counters(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ])),
                        CounterKind::PlusOne,
                        1,
                    ),
                    modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ])),
                        &[Modification::AddKeywords(Keywords::MENACE)],
                        Duration::EndOfTurn,
                    ),
                ])),
        ])
        .wordings(&[
            Wording::of(0).refers(&[(0, Reference::It)]),
            Wording::of(1).refers(&[(0, Reference::It)]),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
