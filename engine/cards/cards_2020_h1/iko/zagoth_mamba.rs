// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagoth Mamba {B}
//! Creature — Nightmare Snake, 1/1
//!
//! Whenever this creature mutates, target creature an opponent controls gets -2/-2 until end of
//! turn.
// End of the generated card header.
// Provisional (unread e15f9171a2cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZagothMamba
    .abilities(&[Ability::triggered(&Trigger::MUTATES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
