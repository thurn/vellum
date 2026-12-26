// Generated from the card store by `just card header`: notes go below the end marker.
//! In Oketra's Name {1}{W}
//! Instant
//!
//! Zombies you control get +2/+1 until end of turn. Other creatures you control get +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    Filter::Whose(&Players::You),
]));

const OTHER_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Zombie)),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::InOketrasName
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            ZOMBIES_YOU_CONTROL,
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        modify(
            OTHER_CREATURES_YOU_CONTROL,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
