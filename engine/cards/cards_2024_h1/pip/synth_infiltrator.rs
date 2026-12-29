// Generated from the card store by `just card header`: notes go below the end marker.
//! Synth Infiltrator {3}{U}{U}
//! Artifact Creature — Synth, 0/0
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! You may have this creature enter as a copy of any creature on the battlefield, except it's a
//! Synth artifact creature in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynthInfiltrator
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Synth),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Synth Infiltrator enters as a Synth artifact creature copy of a creature")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::SynthInfiltrator])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::SynthInfiltrator),
                Resolve,
                ME.answers(
                    DecisionKind::ChooseUpTo,
                    Pick::Card {
                        card: Card::GrizzlyBears,
                    },
                ),
                ME.controls(Card::GrizzlyBears, 2),
            ]),
        Scenario::new(
            "Synth Infiltrator copying a legendary creature you control triggers the legend rule",
        )
        .interaction(&[Card::ThaliaGuardianOfThraben])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::ThaliaGuardianOfThraben,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[Card::SynthInfiltrator])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            ME.casts(Card::SynthInfiltrator),
            Resolve,
            ME.answers(
                DecisionKind::ChooseUpTo,
                Pick::Card {
                    card: Card::ThaliaGuardianOfThraben,
                },
            ),
            ME.answers(
                DecisionKind::ChooseObject,
                Pick::Card {
                    card: Card::ThaliaGuardianOfThraben,
                },
            ),
            ME.controls(Card::ThaliaGuardianOfThraben, 1),
        ]),
    ];
}
