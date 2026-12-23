// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrapact Intimidator {1}{R}
//! Creature — Kavu Scout, 2/1
//!
//! When this creature enters, target opponent may have you create two Lander tokens. If they don't,
//! put two +1/+1 counters on this creature. (A Lander token is an artifact with "{2}, {T},
//! Sacrifice this token: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.")
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::TerrapactIntimidator
    .abilities(&[when_enters(&sequence(&[
        may(target_player(), &create_tokens(you(), &LANDER, 2)),
        if_then(
            Condition::Not(&Condition::Did),
            &add_counters(this(), CounterKind::PlusOne, 2),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
