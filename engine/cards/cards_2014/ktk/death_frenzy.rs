// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Frenzy {3}{B}{G}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn. Whenever a creature dies this turn, you gain 1 life.
// End of the generated card header.
// Provisional (unread 0768177082be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathFrenzy
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&gain_life(you(), 1)),
    ])
    .card();
