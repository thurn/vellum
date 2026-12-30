// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Shield {1}{W}
//! Instant
//!
//! Creatures you control get +0/+1 until end of turn. They get an additional +0/+2 until end of
//! turn unless any player pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticShield
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ),
        unless_any(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(0, 2)],
                Duration::EndOfTurn,
            ),
            each_player(),
            Cost::mana(mana("{2}")),
        ),
    ]))])
    .card();
