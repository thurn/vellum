// Generated from the card store by `just card header`: notes go below the end marker.
//! Reg Barclay, Fidgety Fantasist {2}{U}{R}
//! Legendary Creature — Human Artificer, 1/5
//!
//! Seek out — Whenever you draw your second card each turn, create a token that's a copy of another
//! target creature you control, except it isn't legendary, it's an Illusion artifact in addition to
//! its other types, and it has haste. Exile that token at the beginning of the next end step.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegBarclayFidgetyFantasist
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (4, Reference::That(ReferenceNoun::Token)),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Illusion),
        CopyChange::AddCardTypes(Types::ARTIFACT),
        CopyChange::AddKeywords(Keywords::HASTE),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The second draw makes a copy, which leaves at the next end step.
        Scenario::new("copies on the second draw and exiles the copy")
            .interaction(&[Card::Divination])
            .battlefield(
                P0,
                &[
                    Card::RegBarclayFidgetyFantasist,
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::Divination])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::Divination),
                Resolve,
                Resolve,
                ME.controls(Card::GrizzlyBears, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
            ]),
    ];
}
