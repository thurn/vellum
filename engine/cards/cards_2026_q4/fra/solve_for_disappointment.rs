// Generated from the card store by `just card header`: notes go below the end marker.
//! Solve for Disappointment {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland permanent card from it. That player
//! discards that card.
//! Empower Jace 1. (Put a loyalty counter on a Jace token you control. If you don't control one,
//! first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolveForDisappointment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            empower_jace(Amount::Fixed(1)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
