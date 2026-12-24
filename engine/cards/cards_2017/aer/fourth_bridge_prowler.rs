// Generated from the card store by `just card header`: notes go below the end marker.
//! Fourth Bridge Prowler {B}
//! Creature — Human Rogue, 1/1
//!
//! When this creature enters, you may have target creature get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 5bb38bf6d8e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FourthBridgeProwler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
