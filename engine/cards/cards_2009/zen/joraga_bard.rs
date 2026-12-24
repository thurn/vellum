// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Bard {3}{G}
//! Creature — Elf Rogue Bard Ally, 1/4
//!
//! Whenever this creature or another Ally you control enters, you may have Ally creatures you
//! control gain vigilance until end of turn.
// End of the generated card header.
// Phase draft 8a854f4dba98: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JoragaBard
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Ally),
            ])),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
