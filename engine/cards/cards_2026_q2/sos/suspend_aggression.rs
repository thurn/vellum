// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspend Aggression {1}{R}{W}
//! Instant
//!
//! Exile target nonland permanent and the top card of your library. For each of those cards, its
//! owner may play it until the end of their next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuspendAggression
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            exile(Objects::And(&target(), &top_of_library(&Players::You, 1))),
            owners_may_play_until_next_end(those()),
        ]))])
    .card();
