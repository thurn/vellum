// Generated from the card store by `just card header`: notes go below the end marker.
//! Backdraft Hellkite {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback
//! until end of turn. The flashback cost is equal to its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackdraftHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&gain_flashback(Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
    }))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
