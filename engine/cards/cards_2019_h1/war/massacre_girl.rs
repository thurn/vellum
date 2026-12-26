// Generated from the card store by `just card header`: notes go below the end marker.
//! Massacre Girl {3}{B}{B}
//! Legendary Creature — Human Assassin, 4/4
//!
//! Menace
//! When Massacre Girl enters, each other creature gets -1/-1 until end of turn. Whenever a creature
//! dies this turn, each creature other than Massacre Girl gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHRINK: Effect = modify(
    Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
    &[Modification::ModifyPt(-1, -1)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::MassacreGirl
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&sequence(&[SHRINK, grant_trigger(1)])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&SHRINK),
    ])
    .card();
