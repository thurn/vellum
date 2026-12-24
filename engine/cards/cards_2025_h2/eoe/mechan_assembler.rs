// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechan Assembler {4}{U}
//! Artifact Creature — Robot Artificer, 4/4
//!
//! Whenever another artifact you control enters, create a 2/2 colorless Robot artifact creature
//! token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 963a34467798, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mechan Assembler
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::MechanAssembler
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &ROBOT, 1))])
    .card()
    .creating(&[&ROBOT]);
