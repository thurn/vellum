// Generated from the card store by `just card header`: notes go below the end marker.
//! Stunning Reversal {3}{B}
//! Instant
//!
//! The next time you would lose the game this turn, instead draw seven cards and your life total
//! becomes 1.
//! Exile Stunning Reversal.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NEXT_LOSS: KeywordEffect = KeywordEffect::NextTime(NextTime::LoseGame {
    instead: &sequence(&[draw(you(), 7), set_life(you(), Amount::Fixed(1))]),
});

pub static CARD: CardDef = Printed::StunningReversal
    .abilities(&[Ability::spell().effect(&sequence(&[Effect::Keyword(&NEXT_LOSS), exile(this())]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REVERSAL: &str = Card::StunningReversal;
    const BOLT: &str = Card::LightningBolt;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The next loss this turn draws seven cards and leaves 1 life")
            .interaction(&[BOLT])
            .life(P0, 3)
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[REVERSAL])
            .hand(P1, &[BOLT])
            .library(P0, &[Card::Swamp; 9])
            .actions(&[
                ME.casts(REVERSAL),
                Resolve,
                ME.has(Zone::Exile, REVERSAL, 1),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(1),
                ME.has(Zone::Hand, Card::Swamp, 7),
            ]),
        Scenario::new("One Reversal replaces one loss")
            .interaction(&[BOLT])
            .life(P0, 3)
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[REVERSAL])
            .hand(P1, &[BOLT, BOLT])
            .library(P0, &[Card::Swamp; 9])
            .actions(&[
                ME.casts(REVERSAL),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(1),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                wins(THEM),
            ]),
        Scenario::new("Two Reversals replace two losses")
            .interaction(&[BOLT])
            .life(P0, 3)
            .battlefield(P0, &[Card::Swamp; 8])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[REVERSAL, REVERSAL])
            .hand(P1, &[BOLT, BOLT])
            .library(P0, &[Card::Island; 16])
            .actions(&[
                ME.casts(REVERSAL),
                Resolve,
                ME.casts(REVERSAL),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(1),
                ME.has(Zone::Hand, Card::Island, 7),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(1),
                ME.has(Zone::Hand, Card::Island, 14),
            ]),
        Scenario::new("Fewer than seven cards in the library lose the game after it")
            .interaction(&[BOLT])
            .life(P0, 3)
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[REVERSAL])
            .hand(P1, &[BOLT])
            .library(P0, &[Card::Swamp; 6])
            .actions(&[
                ME.casts(REVERSAL),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                wins(THEM),
            ]),
    ];
}
