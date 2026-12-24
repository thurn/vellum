// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat Contender {B}
//! Creature — Vampire Warrior, 1/1
//!
//! Pay 1 life: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 4af567c40168, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutthroatContender
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(1)]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
