// Generated from the card store by `just card header`: notes go below the end marker.
//! Flying Crane Technique {3}{U}{R}{W}
//! Instant
//!
//! Untap all creatures you control. They gain flying and double strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlyingCraneTechnique
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
