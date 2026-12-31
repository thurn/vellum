// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephalia Academy
//! Land
//!
//! If a spell or ability an opponent controls causes you to discard a card, you may reveal that
//! card and put it on top of your library instead of putting it anywhere else.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NephaliaAcademy
    .abilities(&[
        Ability::replacing(&Replacement::DISCARDED_TO_LIBRARY_TOP),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nephalia Academy does nothing for your own discard with Sift")
                .interaction(&[Card::Memnite, Card::Sift])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::NephaliaAcademy,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::Memnite, Card::Sift])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Sift),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Memnite),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Sift),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::Memnite),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Memnite),
                        count: 1,
                    }),
                ]),
        ];
}
