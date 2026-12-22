// Generated from the card store by `just card header`: notes go below the end marker.
//! Throes of Chaos {3}{R}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Phase draft 2dc73eca0c99: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroesOfChaos
    .abilities(&[Ability::cascade()])
    .casting(&[CastingOption::Retrace])
    .card();
