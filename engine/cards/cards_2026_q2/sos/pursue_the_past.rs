// Generated from the card store by `just card header`: notes go below the end marker.
//! Pursue the Past {R}{W}
//! Sorcery
//!
//! You gain 2 life. You may discard a card. If you do, draw two cards.
//! Flashback {2}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread efe24bf8ecec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PursueThePast
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 2),
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 2)),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}{W}"),
        parts: &[],
    }])
    .card();
