// Generated from the card store by `just card header`: notes go below the end marker.
//! Eager First-Year {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0
//! until end of turn.
// End of the generated card header.
// Provisional (unread 4adf39d9da68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EagerFirstYear
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
