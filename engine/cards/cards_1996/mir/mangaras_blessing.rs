// Generated from the card store by `just card header`: notes go below the end marker.
//! Mangara's Blessing {2}{W}
//! Instant
//!
//! You gain 5 life.
//! When a spell or ability an opponent controls causes you to discard this card, you gain 2 life,
//! and you return this card from your graveyard to your hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MangarasBlessing
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 5)),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&sequence(&[
                gain_life(you(), 2),
                delay_with(2, Objects::TriggeredOnIn(Zone::Graveyard)),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
