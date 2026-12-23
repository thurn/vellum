// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Waterbending {1}{B}{B}
//! Sorcery — Lesson
//!
//! As an additional cost to cast this spell, you may waterbend {4}. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
//! All creatures get -2/-2 until end of turn. If this spell's additional cost was paid, whenever a
//! creature dies this turn, you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::RuinousWaterbending
    .casting(&[CastingOption::Additional {
        cost: ManaCost::generic(4),
        parts: &[CostPart::waterbend(4)],
    }])
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(creature()),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            if_then(Condition::Paid(CastingKind::Additional), &grant_trigger(1)),
        ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::A(creature())).until(Duration::EndOfTurn),
        )
        .effect(&gain_life(you(), 1)),
    ])
    .card();
