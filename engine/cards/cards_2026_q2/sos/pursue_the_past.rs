// Generated from the card store by `just card header`: notes go below the end marker.
//! Pursue the Past {R}{W}
//! Sorcery
//!
//! You gain 2 life. You may discard a card. If you do, draw two cards.
//! Flashback {2}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft efe24bf8ecec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
