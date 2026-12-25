// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexmark Destroyer {4}{B}{B}
//! Artifact Creature — Necron, 6/6
//!
//! Multi-threat Eliminator — This creature can't be blocked except by six or more creatures.
//! Unearth {4}{B}{B} ({4}{B}{B}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread bc92fed58eb4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexmarkDestroyer
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(6))),
        Ability::unearth(mana("{4}{B}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Multi-threat Eliminator")])
    .card();
