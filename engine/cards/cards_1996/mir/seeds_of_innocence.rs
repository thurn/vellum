// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeds of Innocence {1}{G}{G}
//! Sorcery
//!
//! Destroy all artifacts. They can't be regenerated. The controller of each of those artifacts
//! gains life equal to its mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedsOfInnocence
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy_without_regeneration(permanents(Filter::Types(Types::ARTIFACT))),
        for_each_object(
            those(),
            &Effect::GainLife {
                player: controller_of(Objects::Each),
                amount: Amount::ManaValue(Objects::Each),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEEDS: &str = Card::SeedsOfInnocence;
    const TOME: &str = Card::JayemdaeTome;
    const FORESTS: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Each life total counts the permanent as it last was (see CR 608.2h), not the card
        // that is now in the graveyard: 4 for the Tome and 4 for the copy, not Copy
        // Artifact's own 2.
        Scenario::new("Seeds of Innocence reads a copy's mana value as it left")
            .interaction(&[Card::CopyArtifact, TOME])
            .battlefield(
                P0,
                &[
                    TOME,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::CopyArtifact, SEEDS])
            .actions(&[
                ME.casts(Card::CopyArtifact),
                Resolve,
                ME.picks_up_to(TOME),
                ME.casts(SEEDS),
                Resolve,
                ME.life(28),
            ]),
        // The face-down card is Jayemdae Tome, but the permanent destroyed has mana value 0.
        // Only Encroaching Mycosynth's 4 is gained.
        Scenario::new("Seeds of Innocence gives nothing for a face-down artifact")
            .interaction(&[Card::EncroachingMycosynth, TOME])
            .battlefield(P0, FORESTS)
            .permanents(
                P0,
                &[
                    Permanent::new(Card::EncroachingMycosynth),
                    Permanent::new(TOME).face_down(),
                ],
            )
            .hand(P0, &[SEEDS])
            .actions(&[ME.casts(SEEDS), Resolve, ME.life(24)]),
        // "The controller of each of those artifacts": not the owner of the card.
        Scenario::new("Seeds of Innocence pays who controlled a stolen artifact")
            .interaction(&[Card::StealArtifact, TOME])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[TOME])
            .hand(P0, &[Card::StealArtifact, SEEDS])
            .actions(&[
                ME.casts(Card::StealArtifact),
                Resolve,
                ME.controls(TOME, 1),
                ME.casts(SEEDS),
                Resolve,
                ME.life(24),
                THEM.life(20),
            ]),
    ];
}
