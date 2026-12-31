// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Focus {1}{W}
//! Enchantment
//!
//! Whenever a spell or ability an opponent controls causes you to discard a card, you gain 2 life
//! and you may draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static DISCARD: Trigger =
    Trigger::of(TriggerEvent::DiscardedByOpponent, Subject::A(Filter::Any)).whose(Players::You);

pub static CARD: CardDef = Printed::SpiritualFocus
    .abilities(&[Ability::triggered(&DISCARD).effect(&sequence(&[
        gain_life(you(), 2),
        may(you(), &draw(you(), 1)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
