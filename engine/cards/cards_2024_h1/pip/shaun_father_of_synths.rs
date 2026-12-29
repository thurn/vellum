// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaun, Father of Synths {3}{U}{R}
//! Legendary Creature — Human Scientist, 3/4
//!
//! Whenever you attack, you may create a tapped and attacking token that's a copy of target
//! attacking legendary creature you control other than Shaun, except it's not legendary and it's a
//! Synth artifact creature in addition to its other types.
//! When Shaun leaves the battlefield, exile all Synth tokens you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaunFatherOfSynths
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                )
                .other(),
            )
            .effect(&may(
                you(),
                &create_copies_arriving(
                    you(),
                    target(),
                    Amount::Fixed(1),
                    Some(ExceptIx::new(0)),
                    &Arrival::attacking(each_opponent()),
                ),
            )),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Synth),
            Filter::Whose(&Players::You),
            Filter::Token,
        ])))),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Synth),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Shaun creates a nonlegendary attacking Synth copy and exiles Synth tokens on leaving",
        )
        .interaction(&[Card::ThaliaGuardianOfThraben, Card::Unsummon])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(
            P0,
            &[Card::ShaunFatherOfSynths, Card::ThaliaGuardianOfThraben],
        )
        .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
        .hand(P1, &[Card::Unsummon])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(Card::ShaunFatherOfSynths),
            ME.attacks_with(Card::ThaliaGuardianOfThraben),
            // Shaun triggers targeting Thalia (auto-targeted as only legal target).
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            // Nonlegendary Synth token copy survives alongside the original Thalia.
            ME.controls(Card::ThaliaGuardianOfThraben, 2),
            // Opponent bounces Shaun; Shaun's leaves trigger exiles the Synth token.
            // Note: with 2 Thalias on the battlefield, Unsummon costs {2}{U}, so give 3 Islands.
            THEM.casts(Card::Unsummon),
            THEM.targets(Card::ShaunFatherOfSynths),
            Resolve,
            ME.controls(Card::ThaliaGuardianOfThraben, 1),
        ]),
        Scenario::new("Shaun creates two nonlegendary Synth copies with Anointed Procession")
            .interaction(&[Card::ThaliaGuardianOfThraben, Card::AnointedProcession])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[
                    Card::ShaunFatherOfSynths,
                    Card::ThaliaGuardianOfThraben,
                    Card::AnointedProcession,
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(Card::ShaunFatherOfSynths),
                ME.attacks_with(Card::ThaliaGuardianOfThraben),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.controls(Card::ThaliaGuardianOfThraben, 3),
            ]),
        Scenario::new(
            "Shaun's trigger fizzles if the targeted legendary creature leaves before resolution",
        )
        .interaction(&[Card::ThaliaGuardianOfThraben, Card::Unsummon])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(
            P0,
            &[Card::ShaunFatherOfSynths, Card::ThaliaGuardianOfThraben],
        )
        .battlefield(P1, &[Card::Island, Card::Island])
        .hand(P1, &[Card::Unsummon])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(Card::ShaunFatherOfSynths),
            ME.attacks_with(Card::ThaliaGuardianOfThraben),
            THEM.casts(Card::Unsummon),
            THEM.targets(Card::ThaliaGuardianOfThraben),
            Resolve,
            // Trigger fizzles because its sole target left the battlefield.
            ME.controls(Card::ThaliaGuardianOfThraben, 0),
        ]),
    ];
}
