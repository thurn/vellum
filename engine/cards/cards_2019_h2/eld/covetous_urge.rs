// Generated from the card store by `just card header`: notes go below the end marker.
//! Covetous Urge {U/B}{U/B}{U/B}{U/B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from that player's graveyard or
//! hand and exile it. You may cast that card for as long as it remains exiled, and you may spend
//! mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovetousUrge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Graveyard, &target_player(), nonland()),
                    &cards_in(Zone::Hand, &target_player(), nonland()),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.any_color(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
