// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullslither Worm {3}{B}
//! Creature — Worm, 3/3
//!
//! When this creature enters, each opponent discards a card. For each opponent who can't, put two
//! +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Every opponent discards at once. Then the counters for all who had no card to discard are put
/// together, so an effect that adds one more counter adds one, not one for each opponent.
static DISCARD_THEN_GROW: Effect = sequence(&[
    discard(each_opponent(), 1),
    Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Times(2, &Amount::PlayerCount(Players::Unable)),
    },
]);

pub static CARD: CardDef = Printed::SkullslitherWorm
    .abilities(&[when_enters(&DISCARD_THEN_GROW)])
    .card();
