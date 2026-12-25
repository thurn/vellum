// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Vision {3}{R}{R}
//! Enchantment
//!
//! Whenever you cast your first instant or sorcery spell each turn, copy that spell. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (unread 199307e8d6f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleVision
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, instant_or_sorcery())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&copy_spell(Objects::TriggeredOn))])
    .card();
