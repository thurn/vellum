// Generated from the card store by `just card header`: notes go below the end marker.
//! Gods Willing {W}
//! Instant
//!
//! Target creature you control gains protection from the color of your choice until end of turn.
//! (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that color.)
//! Scry 1.
// End of the generated card header.
// Provisional (unread 83e50c0ccfe5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodsWilling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
