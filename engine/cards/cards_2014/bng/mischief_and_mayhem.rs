// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischief and Mayhem {4}{G}
//! Sorcery
//!
//! Up to two target creatures each get +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 1aa27e557514, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MischiefAndMayhem
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
