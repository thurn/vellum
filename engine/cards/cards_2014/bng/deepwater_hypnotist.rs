// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwater Hypnotist {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets
//! -3/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 8ad043588cb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwaterHypnotist
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
