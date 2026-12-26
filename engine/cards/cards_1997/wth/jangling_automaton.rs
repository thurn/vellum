// Generated from the card store by `just card header`: notes go below the end marker.
//! Jangling Automaton {3}
//! Artifact Creature — Construct, 3/2
//!
//! Whenever this creature attacks, untap all creatures defending player controls.
// End of the generated card header.
// Provisional (unread 1de6572f330b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JanglingAutomaton
    .abilities(&[whenever_attacks(&Effect::Untap(permanents(Filter::All(
        &[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ],
    ))))])
    .card();
