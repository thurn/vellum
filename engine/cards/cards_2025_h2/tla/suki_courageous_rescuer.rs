// Generated from the card store by `just card header`: notes go below the end marker.
//! Suki, Courageous Rescuer {1}{W}{W}
//! Legendary Creature — Human Warrior Ally, 2/4
//!
//! Other creatures you control get +1/+0.
//! Whenever another permanent you control leaves the battlefield during your turn, create a 1/1
//! white Ally creature token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
// Token printings as made by: Suki, Courageous Rescuer
static ALLY: CardDef = Token::AllyToken.card();

const ANOTHER_LEAVES: Trigger = Trigger::of(
    TriggerEvent::Leaves,
    Subject::Another(Filter::Whose(&Players::You)),
);

pub static CARD: CardDef = Printed::SukiCourageousRescuer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&ANOTHER_LEAVES)
            .only_if(&Condition::TurnOf(Players::You))
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .card()
    .creating(&[&ALLY]);
