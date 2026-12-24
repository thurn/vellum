// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Trainee {B}
//! Creature — Human Minion, 1/1
//!
//! Sacrifice this creature: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 80b3a6b3cba3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalTrainee
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
