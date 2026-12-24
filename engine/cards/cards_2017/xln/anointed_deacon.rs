// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointed Deacon {4}{B}
//! Creature — Vampire Cleric, 3/3
//!
//! At the beginning of combat on your turn, you may have target Vampire get +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread be608a052f5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointedDeacon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vampire),
            ))
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
