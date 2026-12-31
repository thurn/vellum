// Generated from the card store by `just card header`: notes go below the end marker.
//! Game of Chaos {R}{R}{R}
//! Sorcery
//!
//! Flip a coin. If you win the flip, you gain 1 life and target opponent loses 1 life, and you
//! decide whether to flip again. If you lose the flip, you lose 1 life and that opponent gains 1
//! life, and that player decides whether to flip again. Double the life stakes with each flip.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::GameOfChaos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Keyword(&KeywordEffect::DoublingFlips {
            opponent: target_player(),
            life: 1,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Winning the first flip and stopping moves one life")
            .seed(1)
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::GameOfChaos])
            .actions(&[
                ME.casts(Card::GameOfChaos),
                Resolve,
                ME.no(),
                ME.life(21),
                THEM.life(19),
            ]),
        Scenario::new("After a lost flip the opponent decides whether to flip again")
            .seed(2)
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::GameOfChaos])
            .actions(&[
                ME.casts(Card::GameOfChaos),
                Resolve,
                THEM.no(),
                ME.life(19),
                THEM.life(21),
            ]),
    ];
}
