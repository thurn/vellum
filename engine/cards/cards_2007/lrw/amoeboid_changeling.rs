// Generated from the card store by `just card header`: notes go below the end marker.
//! Amoeboid Changeling {1}{U}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! {T}: Target creature gains all creature types until end of turn.
//! {T}: Target creature loses all creature types until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmoeboidChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddEveryCreatureType],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::LoseCreatureTypes],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMOEBOID: &str = Card::AmoeboidChangeling;
    const LORD: &str = Card::LordOfAtlantis;
    const PEARL: &str = Card::MerfolkOfThePearlTrident;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "a Merfolk that loses its creature types leaves its lord's effect for a turn",
        )
        .interaction(&[LORD])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[AMOEBOID, LORD, PEARL])
        .actions(&[
            ME.pt(PEARL, 2, 2),
            ME.activates(AMOEBOID, 1),
            ME.targets(PEARL),
            Resolve,
            ME.has_subtype(PEARL, Subtype::Merfolk, false),
            ME.pt(PEARL, 1, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.has_subtype(PEARL, Subtype::Merfolk, true),
            ME.pt(PEARL, 2, 2),
        ]),
        Scenario::new("a changeling that targets itself loses changeling's creature types")
            .interaction(&[LORD])
            .battlefield(P0, &[AMOEBOID, LORD])
            .actions(&[
                ME.pt(AMOEBOID, 2, 2),
                ME.activates(AMOEBOID, 1),
                ME.targets(AMOEBOID),
                Resolve,
                ME.has_subtype(AMOEBOID, Subtype::Shapeshifter, false),
                ME.has_subtype(AMOEBOID, Subtype::Merfolk, false),
                ME.creature(AMOEBOID, true),
                ME.pt(AMOEBOID, 1, 1),
            ]),
        Scenario::new("creature types gained after they were lost stay")
            .interaction(&[LORD])
            .battlefield(P0, &[AMOEBOID, AMOEBOID, LORD])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(AMOEBOID, 1),
                ME.targets(BEARS),
                Resolve,
                THEM.has_subtype(BEARS, Subtype::Bear, false),
                ME.activates(AMOEBOID, 0),
                ME.targets(BEARS),
                Resolve,
                THEM.has_subtype(BEARS, Subtype::Bear, true),
                THEM.pt(BEARS, 3, 3),
            ]),
        Scenario::new("creature types lost after they were gained are gone")
            .interaction(&[LORD])
            .battlefield(P0, &[AMOEBOID, AMOEBOID, LORD])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(AMOEBOID, 0),
                ME.targets(BEARS),
                Resolve,
                THEM.pt(BEARS, 3, 3),
                ME.activates(AMOEBOID, 1),
                ME.targets(BEARS),
                Resolve,
                THEM.has_subtype(BEARS, Subtype::Bear, false),
                THEM.pt(BEARS, 2, 2),
            ]),
    ];
}
