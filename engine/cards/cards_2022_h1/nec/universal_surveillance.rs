// Generated from the card store by `just card header`: notes go below the end marker.
//! Universal Surveillance {X}{U}{U}{U}
//! Sorcery
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Draw X cards.
// End of the generated card header.
// Provisional (unread 1b6153e50374, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniversalSurveillance
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
