// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally of Wings {1}{W}
//! Instant
//!
//! Untap all creatures you control. Creatures you control with flying get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread f2a39e9cb37f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyOfWings
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
