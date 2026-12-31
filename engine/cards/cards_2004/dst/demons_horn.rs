// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Horn {2}
//! Artifact
//!
//! Whenever a player casts a black spell, you may gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsHorn
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::BLACK),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Demon's Horn triggers for an opponent's black Abyssal Gatekeeper")
                .interaction(&[Card::AbyssalGatekeeper])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::AbyssalGatekeeper])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::DemonsHorn])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::AbyssalGatekeeper),
                    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::AbyssalGatekeeper,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 21,
                    }),
                ]),
        ];
}
