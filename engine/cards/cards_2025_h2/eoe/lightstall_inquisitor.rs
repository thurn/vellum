// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightstall Inquisitor {W}
//! Creature — Angel Wizard, 2/1
//!
//! Vigilance
//! When this creature enters, each opponent exiles a card from their hand and may play that card
//! for as long as it remains exiled. Each spell cast this way costs {1} more to cast. Each land
//! played this way enters tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightstallInquisitor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&for_each_player(
        Players::EachOpponent,
        &sequence(&[
            choose(
                that_player(),
                hand_of(&that_player()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            permit_cast(
                that_player(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .costing_more(1)
                    .played()
                    .lands_entering_tapped(),
            ),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Lightstall Inquisitor makes an opponent's Savannah enter tapped")
                .interaction(&[Card::Savannah])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Plains])
                .hand(P0, &[Card::LightstallInquisitor])
                .library(P0, &[Card::Island; 20])
                .hand(P1, &[Card::Savannah])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LightstallInquisitor),
                    Action::PlayLand {
                        player: P1,
                        card: Card::Savannah,
                    },
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Savannah,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Savannah,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Savannah,
                        count: 1,
                    }),
                ]),
        ];
}
