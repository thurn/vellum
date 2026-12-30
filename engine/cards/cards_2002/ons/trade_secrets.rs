// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade Secrets {1}{U}{U}
//! Sorcery
//!
//! Target opponent draws two cards, then you draw up to four cards. That opponent may repeat this
//! process as many times as they choose.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TradeSecrets
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&may_repeat(
            target_player(),
            &sequence(&[draw(target_player(), 2), draw_up_to(you(), 4)]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SECRETS: &str = Card::TradeSecrets;

    pub const SCENARIOS: &[Scenario] = &[
        // The caster's library is short of four cards by the second draw.
        Scenario::new("the opponent repeats the process once")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[SECRETS])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(SECRETS),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                THEM.yes(),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                THEM.no(),
                ME.has(Zone::Hand, Card::Island, 3),
                THEM.has(Zone::Hand, Card::Island, 4),
            ]),
    ];
}
