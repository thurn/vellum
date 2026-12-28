// Generated from the card store by `just card header`: notes go below the end marker.
//! Pavel Chekov, First Posting {2}{G}{U}
//! Legendary Creature — Human Pilot, 1/4
//!
//! If you would draw a card, you may instead choose land or nonland and reveal cards from the top
//! of your library until you reveal a card of the chosen kind. Put that card into your hand and put
//! all other cards revealed this way on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PavelChekovFirstPosting
    .abilities(&[
        Ability::replacing(&Replacement::may_replace_draws(Players::You)).effect(&Effect::Choice(
            ChoiceEffect::ChooseLandOrNonlandRevealUntil,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pavel Chekov takes the next nonland card in place of a draw")
                .battlefield(P0, &[Card::PavelChekovFirstPosting])
                .library(P0, &[Card::Island, Prop::Vanilla, Card::Mountain])
                .library(P1, &[Card::Mountain, Card::Mountain])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    ME.passes(),
                    ME.yes(),
                    ME.no(),
                    ME.has(Zone::Hand, Prop::Vanilla, 1),
                    ME.has(Zone::Library, Card::Island, 1),
                    ME.has(Zone::Library, Card::Mountain, 1),
                ]),
        ];
}
