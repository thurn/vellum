// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Cry {2}{W}
//! Instant
//!
//! Untap all white creatures you control.
//! Whenever a creature blocks this turn, it gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BattleCry
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
                Filter::Whose(&Players::You),
            ]))),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Blocks { what: None }, Subject::A(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
