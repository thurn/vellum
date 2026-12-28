// Generated from the card store by `just card header`: notes go below the end marker.
//! Storage Matrix {3}
//! Artifact
//!
//! As long as this artifact is untapped, each player chooses artifact, creature, or land during
//! their untap step. That player can untap only permanents of the chosen type this step.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StorageMatrix
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapOnlyChosenType(&[Types::ARTIFACT, Types::CREATURE, Types::LAND]),
        when: When::AsUsual,
    })
    .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MATRIX: &str = Card::StorageMatrix;

    pub const SCENARIOS: &[Scenario] = &[
        // The choice lasts for the untap step: what is not of the chosen type stays tapped.
        Scenario::new("Storage Matrix untaps only lands when land is chosen")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Prop::Artifact).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Land"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::Island, 0),
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Prop::Artifact, 1),
            ]),
        // A permanent with two of the types untaps for either.
        Scenario::new("Storage Matrix untaps an artifact creature when artifact is chosen")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::ColorlessCreature).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Artifact"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::ColorlessCreature, 0),
                ME.tapped(Card::Island, 1),
            ]),
        // A permanent with two of the types untaps for either.
        Scenario::new("Storage Matrix untaps an artifact creature when creature is chosen")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::ColorlessCreature).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Creature"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::ColorlessCreature, 0),
                ME.tapped(Card::Island, 1),
            ]),
        // Each untapped Storage Matrix asks for a type of its own, and each keeps tapped what is not of
        // the type chosen for it.
        Scenario::new("Two Storage Matrices untap only what is of both chosen types")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX, MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Prop::Artifact).tapped(),
                    Permanent::new(Prop::ColorlessCreature).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Artifact"),
                ME.chooses_named("Creature"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::ColorlessCreature, 0),
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Prop::Artifact, 1),
            ]),
        // Whether it is untapped is read before anything untaps.
        Scenario::new("A tapped Storage Matrix asks nothing as it untaps itself")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .permanents(
                P0,
                &[
                    Permanent::new(MATRIX).tapped(),
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::Vanilla).tapped(),
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(MATRIX, 0),
                ME.tapped(Card::Island, 0),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        // Each player chooses during their own untap step.
        Scenario::new("Storage Matrix asks its controller's opponent too")
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::Vanilla).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Creature"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::Island, 1),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        // An effect that limits how many permanents untap combines with this one.
        Scenario::new("Storage Matrix and Stoic Angel together untap one creature")
            .interaction(&[Card::StoicAngel])
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX, Card::StoicAngel])
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Prop::GreenCreature).tapped(),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Creature"),
                ME.picks_up_to(Prop::GreenCreature),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::GreenCreature, 0),
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Card::Island, 1),
            ]),
        // Its controller is asked whether to keep it tapped only if it would untap.
        Scenario::new("Amber Prison may stay tapped after artifact is chosen")
            .interaction(&[Card::AmberPrison])
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::AmberPrison).tapped(),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Artifact"),
                ME.picks_up_to(Card::AmberPrison),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::AmberPrison, 1),
                ME.tapped(Card::Island, 1),
            ]),
        // Its controller is asked whether to keep it tapped only if it would untap.
        Scenario::new("Amber Prison stays tapped unasked after land is chosen")
            .interaction(&[Card::AmberPrison])
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .battlefield(P0, &[MATRIX])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::AmberPrison).tapped(),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .actions(&[
                ME.chooses_named("Land"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::AmberPrison, 1),
                ME.tapped(Card::Island, 0),
            ]),
    ];
}
