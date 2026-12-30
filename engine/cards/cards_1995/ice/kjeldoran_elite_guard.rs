// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Elite Guard {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! {T}: Target creature gets +2/+2 until end of turn. When that creature leaves the battlefield
//! this turn, sacrifice this creature. Activate only during combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranEliteGuard
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::Carried(Filter::Any),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
