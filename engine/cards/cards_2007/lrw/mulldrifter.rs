// Generated from the card store by `just card header`: notes go below the end marker.
//! Mulldrifter {4}{U}
//! Creature — Elemental, 2/2
//!
//! Flying
//! When this creature enters, draw two cards.
//! Evoke {2}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mulldrifter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 2)), Ability::evoke()])
    .casting(&[CastingOption::Evoke {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mulldrifter flickered by Ghostly Flicker draws two more cards")
                .interaction(&[Card::GhostlyFlicker, Card::MerfolkLooter])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Mulldrifter,
                        Card::MerfolkLooter,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::GhostlyFlicker])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::GhostlyFlicker),
                    Action::choose(P0, DecisionKind::Target, Card::Mulldrifter),
                    Action::choose(P0, DecisionKind::Target, Card::MerfolkLooter),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Mulldrifter,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MerfolkLooter,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::GhostlyFlicker),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
