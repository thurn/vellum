// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Assault {3}{G}{G}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn. Whenever a creature blocks this turn, its
//! controller gets a poison counter.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::NoxiousAssault
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Blocks { what: None }, Subject::A(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&add_player_counters(
            controller_of(that_card()),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();
