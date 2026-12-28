// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Augermage {B}{B}{R}
//! Creature — Human Wizard, 3/2
//!
//! First strike
//! {T}: Reveal your hand and discard a card of target opponent's choice. Then that player reveals
//! their hand and discards a card of your choice. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosAugermage
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&Players::You)),
            choose(
                target_player(),
                cards_in(Zone::Hand, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))
        .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
