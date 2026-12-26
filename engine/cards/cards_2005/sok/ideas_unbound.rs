// Generated from the card store by `just card header`: notes go below the end marker.
//! Ideas Unbound {U}{U}
//! Sorcery — Arcane
//!
//! Draw three cards. Discard three cards at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 3b1e8e4c829b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdeasUnbound
    .abilities(&[
        Ability::spell().effect(&sequence(&[draw(you(), 3), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&discard(you(), 3)),
    ])
    .card();
