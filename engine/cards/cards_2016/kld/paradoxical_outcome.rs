// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradoxical Outcome {3}{U}
//! Instant
//!
//! Return any number of target nonland, nontoken permanents you control to their owners' hands.
//! Draw a card for each card returned to your hand this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadoxicalOutcome
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::Draw {
                player: you(),
                // "Each card returned to your hand": a stolen permanent goes to its
                // owner's hand, and a replacement effect can send one elsewhere.
                count: Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::All(&[Filter::InZone(Zone::Hand), Filter::Owned(&Players::You)]),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OUTCOME: &str = Card::ParadoxicalOutcome;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Paradoxical Outcome with no targets draws nothing")
            .interaction(&[Card::SolRing])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::SolRing,
                ],
            )
            .hand(P0, &[OUTCOME])
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.casts(OUTCOME),
                ME.target_count(0),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Battlefield, Card::SolRing, 1),
            ]),
        // CR 608.2b: the target that left is not returned, so it draws no card.
        Scenario::new("Paradoxical Outcome draws nothing for a target that already left")
            .interaction(&[Card::SolRing])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::SolRing,
                    Prop::Artifact,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[OUTCOME])
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Card::Forest; 3])
            .actions(&[
                ME.casts(OUTCOME),
                ME.target_count(2),
                ME.targets(Card::SolRing),
                THEM.casts(Prop::Removal),
                THEM.targets(Card::SolRing),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has_cards(Zone::Hand, 3),
            ]),
        // Ruling 2: a permanent you control but don't own goes to its owner's hand.
        Scenario::new("Paradoxical Outcome draws nothing for a stolen permanent")
            .interaction(&[Card::SolRing, Card::ActOfTreason])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::SolRing,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::ActOfTreason, OUTCOME])
            .library(P0, &[Card::Forest; 3])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.casts(OUTCOME),
                ME.target_count(2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Hand, Prop::GreenCreature, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
