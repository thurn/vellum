// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Nightstalker {3}{B}
//! Creature — Nightstalker, 2/2
//!
//! Whenever this creature attacks and isn't blocked, defending player discards a card.
// End of the generated card header.
// Provisional (unread d2d128b1f8bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalNightstalker
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .effect(&discard(defending_player(), 1))])
    .card();
