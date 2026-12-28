// Generated from the card store by `just card header`: notes go below the end marker.
//! Dementia Sliver {3}{U}{B}
//! Creature — Sliver, 3/3
//!
//! All Slivers have "{T}: Choose a card name. Target opponent reveals a card at random from their
//! hand. If that card has the chosen name, that player discards it. Activate only during your
//! turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DementiaSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            Effect::ChooseAtRandom(hand_of(&target_player())),
            Effect::Reveal(those()),
            if_then(Condition::HasChosenName(those()), &discard_cards(those())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
