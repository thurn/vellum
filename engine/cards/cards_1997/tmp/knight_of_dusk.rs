// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Dusk {1}{B}{B}
//! Creature — Human Knight, 2/2
//!
//! {B}{B}: Destroy target creature blocking this creature.
// End of the generated card header.
// Provisional (unread 0133b4aafe84, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfDusk
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Murder in response does not save Knight of Dusk's blocker")
            .interaction(&[Card::Murder])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::KnightOfDusk,
                ],
            )
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &["Silvercoat Lion"])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::KnightOfDusk),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Blocker, "Silvercoat Lion"),
                Action::activate(P0, Card::KnightOfDusk, 0),
                Action::cast(P0, Card::Murder),
                Action::choose(P0, DecisionKind::Target, Card::KnightOfDusk),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::KnightOfDusk,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Silvercoat Lion",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::KnightOfDusk),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
            ]),
        Scenario::new("Knight of Dusk blinked in response still destroys its blocker")
            .interaction(&[Card::MomentaryBlink, Card::Scrubland])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Scrubland,
                    Card::Scrubland,
                    Card::Scrubland,
                    Card::Scrubland,
                    Card::KnightOfDusk,
                ],
            )
            .hand(P0, &[Card::MomentaryBlink])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &["Silvercoat Lion"])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::KnightOfDusk),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Blocker, "Silvercoat Lion"),
                Action::activate(P0, Card::KnightOfDusk, 0),
                Action::cast(P0, Card::MomentaryBlink),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::KnightOfDusk,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Silvercoat Lion",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::KnightOfDusk),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
            ]),
    ];
}
