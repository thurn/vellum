// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood of Cockroaches {1}{B}
//! Creature — Insect, 1/1
//!
//! When this creature is put into your graveyard from the battlefield, at the beginning of the next
//! end step, you lose 1 life and return this card to your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodOfCockroaches
    .abilities(&[
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sequence(&[lose_life(you(), 1), return_to_hand(carried_object())])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
