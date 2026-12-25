// Generated from the card store by `just card header`: notes go below the end marker.
//! Automated Assembly Line {1}{W}
//! Artifact
//!
//! Whenever one or more artifact creatures you control deal combat damage to a player, you get {E}
//! (an energy counter).
//! Pay {E}{E}{E}: Create a tapped 3/3 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (unread c6061e3d829c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Automated Assembly Line
static ROBOT: CardDef = Token::RobotToken.card();
const TRIGGER_1: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::AutomatedAssemblyLine
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            3,
        )]))
        .effect(&create_tapped_tokens(you(), &ROBOT, 1)),
    ])
    .card()
    .creating(&[&ROBOT]);
