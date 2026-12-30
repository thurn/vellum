// Generated from the card store by `just card header`: notes go below the end marker.
//! Grey Knight Paragon {4}{W}
//! Creature — Astartes Knight, 4/4
//!
//! Flash
//! Rites of Banishment — When this creature enters, destroy target attacking creature. If that
//! creature is a Demon, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreyKnightParagon
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&if_else(
            Condition::Is(target(), Filter::Subtype(Subtype::Demon)),
            &exile(target()),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Rites of Banishment")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARAGON: &str = Card::GreyKnightParagon;
    const DEMON: &str = Card::PinkHorror;

    const TABLE: Scenario = Scenario::setup()
        .hand(P0, &[PARAGON])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Grey Knight Paragon exiles an attacking Demon, which does not die")
            .interaction(&[DEMON])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    DEMON,
                ],
            )
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(DEMON),
                ME.casts(PARAGON),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, DEMON, 1),
                ME.controls("Blue Horror", 0),
            ]),
        TABLE
            .titled("Grey Knight Paragon destroys an attacking creature that is no Demon")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.casts(PARAGON),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
