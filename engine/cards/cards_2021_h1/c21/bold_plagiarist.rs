// Generated from the card store by `just card header`: notes go below the end marker.
//! Bold Plagiarist {3}{B}
//! Creature — Vampire Rogue, 2/2
//!
//! Flash
//! Whenever an opponent puts one or more counters on a creature they control, they put the same
//! number and kind of counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "A creature they control": one of the player who puts the counters.
const THEIR_CREATURE: Filter = Filter::All(&[creature(), Filter::Whose(&Players::ThatPlayer)]);

pub static CARD: CardDef = Printed::BoldPlagiarist
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(None, Subject::A(THEIR_CREATURE))
                .whose(Players::EachOpponent)
                .batched()
        },
    )
    .effect(&repeat_placed_counters(this()))])
    .card();
