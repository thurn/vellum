// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm Surge {2}{B}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Creatures you control get +2/+0 until end of turn. Colorless creatures you control also gain
//! first strike until end of turn.
// End of the generated card header.
// Provisional (unread 8098ed6eebc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmSurge
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
