// Generated from the card store by `just card header`: notes go below the end marker.
//! Boa Constrictor {4}{G}
//! Creature — Snake, 3/3
//!
//! {T}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread c87a5136e0ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoaConstrictor
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
