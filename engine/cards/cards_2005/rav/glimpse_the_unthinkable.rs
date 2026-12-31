// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Unthinkable {U}{B}
//! Sorcery
//!
//! Target player mills ten cards.
// End of the generated card header.
// Provisional (unread 6efb8266f5b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseTheUnthinkable
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 10))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Voracious Brood gets a counter for each creature card milled")
                .interaction(&["Voracious Brood"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Voracious Brood", "Island", "Swamp"])
                .hand(P0, &["Glimpse the Unthinkable"])
                .library(P0, &["Forest", "Grizzly Bears", "Grizzly Bears"])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Voracious Brood",
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::cast(P0, "Glimpse the Unthinkable"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Grizzly Bears"),
                        count: 2,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Voracious Brood",
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                ]),
        ];
}
