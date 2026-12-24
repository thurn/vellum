// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Discipline {4}{W}
//! Sorcery
//!
//! Tap all creatures your opponents control. Creatures you control gain lifelink until end of turn.
// End of the generated card header.
// Provisional (unread ec375c20bd91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondOfDiscipline
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
