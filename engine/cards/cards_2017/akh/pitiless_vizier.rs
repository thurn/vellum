// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Vizier {3}{B}
//! Creature — Minotaur Cleric, 4/2
//!
//! Whenever you cycle or discard a card, this creature gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still
//! dies.)
// End of the generated card header.
// Provisional (unread 4959eed6837d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitilessVizier
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
