// Generated from the card store by `just card header`: notes go below the end marker.
//! Singing Tree {3}{G}
//! Creature — Plant, 0/3
//!
//! {T}: Target attacking creature has base power 0 until end of turn.
// End of the generated card header.
// Provisional (unread 491a0de12044, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SingingTree
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetBasePower(&Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();
