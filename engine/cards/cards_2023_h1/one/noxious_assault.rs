// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Assault {3}{G}{G}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn. Whenever a creature blocks this turn, its
//! controller gets a poison counter.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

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
            controller_of(Objects::TriggeredOn),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ATTACKER: &str = Prop::Vanilla;
    const FIRST: &str = Prop::GreenCreature;
    const SECOND: &str = Prop::Flier;

    /// The ability triggers once for each creature that blocks (CR 603.2c).
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Noxious Assault gives a poison counter to the controller of each creature that blocks",
    )
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            ATTACKER,
        ],
    )
    .hand(P0, &[Card::NoxiousAssault])
    .battlefield(P1, &[FIRST, SECOND])
    .actions(&[
        ME.casts(Card::NoxiousAssault),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ATTACKER),
        Action::choose(P1, DecisionKind::Blocker, FIRST),
        Action::choose(P1, DecisionKind::Blocker, SECOND),
        ME.chooses(DecisionKind::TriggerOrder, Card::NoxiousAssault),
        stack(2),
        Resolve,
        Resolve,
        THEM.player_counters(CounterKind::Poison, 2),
        ME.player_counters(CounterKind::Poison, 0),
    ])];
}
