// Generated from the card store by `just card header`: notes go below the end marker.
//! Warhost's Frenzy {2}{R}
//! Instant
//!
//! Kicker {B} (You may pay an additional {B} as you cast this spell.)
//! Creatures you control get +2/+0 until end of turn. If this spell was kicked, whenever a creature
//! you control dies this turn, draw a card.
// End of the generated card header.
// Provisional (unread acc6fd9b6032, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarhostsFrenzy
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            if_then(Condition::Paid(CastingKind::Kicker), &grant_trigger(1)),
        ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
