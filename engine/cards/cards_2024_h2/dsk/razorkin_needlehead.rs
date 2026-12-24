// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorkin Needlehead {R}{R}
//! Creature — Human Assassin, 2/2
//!
//! This creature has first strike during your turn.
//! Whenever an opponent draws a card, this creature deals 1 damage to them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorkinNeedlehead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
