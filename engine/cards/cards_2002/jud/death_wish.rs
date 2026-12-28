// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Wish {1}{B}{B}
//! Sorcery
//!
//! You may put a card you own from outside the game into your hand. You lose half your life,
//! rounded up. Exile Death Wish.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathWish
    .abilities(&[Ability::spell().effect(&sequence(&[
        wish_into_hand_unrevealed(),
        Effect::LoseLife {
            player: you(),
            amount: Amount::Half {
                of: &Amount::Life(Players::You),
                round_up: true,
            },
        },
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WISH: &str = Card::DeathWish;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Death Wish brings in any card and halves odd life up")
                .battlefield(P0, &[Card::Swamp; 3])
                .hand(P0, &[WISH])
                .life(P0, 15)
                .sideboard(P0, &[Card::Plains])
                .actions(&[
                    ME.casts(WISH),
                    Resolve,
                    ME.picks_up_to(Card::Plains),
                    ME.has(Zone::Hand, Card::Plains, 1),
                    ME.life(7),
                    ME.has(Zone::Exile, WISH, 1),
                ]),
        ];
}
