// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Measures {B}
//! Instant
//!
//! Target creature gets +1/-1 until end of turn. When it dies under your control this turn, draw
//! two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateMeasures
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, -1)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 2)),
    ])
    .card();
