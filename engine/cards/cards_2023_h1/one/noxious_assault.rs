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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The controller of a blocking creature gets a poison counter",
    )
    .hand(P0, &[Card::NoxiousAssault])
    .battlefield(P0, &[Card::Forest; 5])
    .battlefield(P0, &[Prop::Vanilla])
    .battlefield(P1, &[Prop::Vanilla])
    .actions(&[
        ME.casts(Card::NoxiousAssault),
        Resolve,
        ME.attacks_with(Prop::Vanilla),
        ME.done_attacking(),
        THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
        Resolve,
        THEM.player_counters(CounterKind::Poison, 1),
        ME.player_counters(CounterKind::Poison, 0),
    ])];
}
