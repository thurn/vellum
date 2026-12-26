// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Mimic {2}
//! Creature — Eldrazi, 2/1
//!
//! Whenever another colorless creature you control enters, you may have this creature's base power
//! and toughness become equal to that creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::EldraziMimic
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colorless,
            yours(),
        ])),
    ))
    .effect(&may(
        you(),
        &modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Power(Objects::TriggeredOn),
                &Amount::Toughness(Objects::TriggeredOn),
            )],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
