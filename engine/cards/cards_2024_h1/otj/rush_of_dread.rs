// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Dread {1}{B}{B}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Target opponent sacrifices half the creatures they control of their choice, rounded up.
//! + {2} — Target opponent discards half the cards in their hand, rounded up.
//! + {2} — Target opponent loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT: Players = target_player();

pub static CARD: CardDef = Printed::RushOfDread
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &sacrifice_half(
                OPPONENT,
                creature(),
                &Amount::Count(&permanents_controlled_by(&OPPONENT, creature())),
                true,
            ),
            &[TargetSpec::opponent()],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &Effect::Discard {
                player: OPPONENT,
                count: Amount::Half {
                    of: &Amount::Count(&hand_of(&OPPONENT)),
                    round_up: true,
                },
            },
            &[TargetSpec::opponent()],
        )
        .costed(mana("{2}"), None),
        Mode::new(
            &Effect::LoseLife {
                player: OPPONENT,
                amount: Amount::Half {
                    of: &Amount::Life(OPPONENT),
                    round_up: true,
                },
            },
            &[TargetSpec::opponent()],
        )
        .costed(mana("{2}"), None),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
