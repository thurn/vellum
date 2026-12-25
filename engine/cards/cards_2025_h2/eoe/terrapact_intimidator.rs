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
    use crate::tokens::LANDER_TOKEN;

    const INTIMIDATOR: &str = Card::TerrapactIntimidator;

    /// The Intimidator enters and its trigger asks the opponent.
    const fn entered(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[INTIMIDATOR])
            .battlefield(P0, &[Card::Mountain; 2])
    }

    pub const SCENARIOS: &[Scenario] = &[
        entered("The opponent gives two Landers instead of counters").actions(&[
            ME.casts(INTIMIDATOR),
            Resolve,
            Resolve,
            THEM.yes(),
            ME.controls(LANDER_TOKEN, 2),
            ME.has(Zone::Battlefield, INTIMIDATOR, 1),
        ]),
        entered("The opponent refuses and the Intimidator gets two counters").actions(&[
            ME.casts(INTIMIDATOR),
            Resolve,
            Resolve,
            THEM.no(),
            ME.controls(LANDER_TOKEN, 0),
            ME.counters(INTIMIDATOR, CounterKind::PlusOne, 2),
        ]),
    ];
}
