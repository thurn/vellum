// Generated from the card store by `just card header`: notes go below the end marker.
//! Shock {R}
//! Instant
//!
//! Shock deals 2 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vorinclex halves Rite of Passage's single counter to none")
                .interaction(&[Card::VorinclexMonstrousRaider, Card::RiteOfPassage])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Watchwolf, Card::RiteOfPassage, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::VorinclexMonstrousRaider])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::choose(P0, DecisionKind::Target, Card::Watchwolf),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::Watchwolf,
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                ]),
        ];
}
