// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenbelt Radical {3}{G}
//! Creature — Centaur Citizen, 4/4
//!
//! Disguise {5}{G}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, put a +1/+1 counter on each creature you control.
//! Creatures you control gain trample until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenbeltRadical
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{5}{G}{G}")))])
    .card();
