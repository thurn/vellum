// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Apprentice {W}{B}
//! Creature — Human Warlock, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature gets +1/+0
//! until end of turn.
// End of the generated card header.
// Provisional (unread a1ec404faad7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillApprentice
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
