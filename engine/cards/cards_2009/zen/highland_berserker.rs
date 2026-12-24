// Generated from the card store by `just card header`: notes go below the end marker.
//! Highland Berserker {1}{R}
//! Creature — Human Berserker Ally, 2/1
//!
//! Whenever this creature or another Ally you control enters, you may have Ally creatures you
//! control gain first strike until end of turn.
// End of the generated card header.
// Phase draft a04ec2d2035e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HighlandBerserker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Ally),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
