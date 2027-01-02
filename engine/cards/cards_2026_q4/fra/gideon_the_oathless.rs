// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon the Oathless {2}{B}
//! Legendary Creature — Human Mercenary, 3/3
//!
//! Ward—Discard a card.
//! Whenever a creature an opponent controls enters, Gideon deals 1 damage to that player.
//! Whenever an opponent activates a loyalty ability, Gideon deals 1 damage to that player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const THEIR_CREATURE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::GideonTheOathless
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&THEIR_CREATURE).effect(&deal_damage_to(that_player(), 1)),
        Ability::triggered(&Trigger::activates_loyalty(
            Players::EachOpponent,
            Filter::Any,
        ))
        .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
