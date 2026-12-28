// Generated from the card store by `just card header`: notes go below the end marker.
//! Pure Intentions {W}
//! Instant — Arcane
//!
//! Whenever a spell or ability an opponent controls causes you to discard cards this turn, return
//! those cards from your graveyard to your hand.
//! When a spell or ability an opponent controls causes you to discard this card, return this card
//! from your graveyard to your hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PureIntentions
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::DiscardedByOpponent,
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::You)
            .until(Duration::EndOfTurn),
        )
        .effect(&return_to_hand(that_card_from_your_graveyard())),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&delay(3)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::ThisIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
