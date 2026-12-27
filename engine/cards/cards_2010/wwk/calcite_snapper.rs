// Generated from the card store by `just card header`: notes go below the end marker.
//! Calcite Snapper {1}{U}{U}
//! Creature — Turtle, 1/4
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Landfall — Whenever a land you control enters, you may switch this creature's power and
//! toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CalciteSnapper
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&may(
        you(),
        &modify(this(), &[Modification::SwitchPt], Duration::EndOfTurn),
    ))])
    .card();
