// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Passage
//! Land
//!
//! {T}, Pay 1 life, Sacrifice this land: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle. You may behold an Elf. If you do, untap that land. (To behold
//! an Elf, choose an Elf you control or reveal an Elf card from your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenPassage
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Life(1),
        CostPart::SACRIFICE,
    ]))
    .effect(&sequence(&[
        search(
            you(),
            Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
            Found::OntoBattlefieldTapped,
        ),
        may(
            you(),
            &Effect::Keyword(&KeywordEffect::Behold {
                filter: &Filter::Subtype(Subtype::Elf),
            }),
        ),
        if_then(if_you_do(), &Effect::Untap(those())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PASSAGE: &str = Card::ElvenPassage;
    const FOREST: &str = Card::Forest;
    const ELF: &str = Card::LlanowarElves;

    const BASE: Scenario = Scenario::new("")
        .interaction(&[ELF])
        .battlefield(P0, &[PASSAGE])
        .library(P0, &[FOREST, FOREST]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Beholding an Elf in hand untaps the land that was found")
            .hand(P0, &[ELF])
            .actions(&[
                ME.activates(PASSAGE, 0),
                ME.life(19),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.yes(),
                ME.controls(FOREST, 1),
                ME.tapped(FOREST, 0),
                ME.has(Zone::Hand, ELF, 1),
            ]),
        BASE.titled("The land stays tapped when its controller beholds nothing")
            .hand(P0, &[ELF])
            .actions(&[
                ME.activates(PASSAGE, 0),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.no(),
                ME.tapped(FOREST, 1),
            ]),
        BASE.titled("An Elf may be beheld though no land was found")
            .hand(P0, &[ELF])
            .actions(&[
                ME.activates(PASSAGE, 0),
                Resolve,
                ME.done_picking(),
                ME.yes(),
                ME.controls(FOREST, 0),
                stack(0),
            ]),
    ];
}
