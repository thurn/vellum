// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Tormentor {2}{B}
//! Creature — Human Pirate, 2/2
//!
//! Raid — When this creature enters, if you attacked this turn, target opponent discards a card.
// End of the generated card header.
// Provisional (unread 857e1f37c102, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeTormentor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Deadeye Tormentor's raid discards after an attack")
                .interaction(&[Card::RagingGoblin])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[Card::Swamp, Card::Swamp, Card::Swamp, "Raging Goblin"],
                )
                .hand(P0, &[Card::DeadeyeTormentor])
                .library(P0, &[Card::Island; 20])
                .hand(P1, &["Ornithopter"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Raging Goblin"),
                    Action::cast(P0, Card::DeadeyeTormentor),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Ornithopter"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Ornithopter"),
                        count: 1,
                    }),
                ]),
        ];
}
