// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Shaper {1}{U/B}
//! Creature — Octopus Wizard, 1/3
//!
//! At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.
//! {2}: Put target card from your graveyard on the bottom of your library.
//!
//! Omit Variables {U/B}
//! Sorcery
//!
//! Mill three cards. (Put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared."
const PREPARES: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .only_if(&Condition::Not(&Condition::Is(this(), prepared())))
    .effect(&prepare(this()));

pub static CARD: CardDef = card_with_shape(
    Card::ParadoxShaperOmitVariables,
    PrintedShape::ParadoxShaper,
    &[
        Printed::ParadoxShaper
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
            .abilities(&[
                PREPARES,
                Ability::activated(Cost::mana(mana("{2}")))
                    .target(&TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::Whose(&Players::You),
                    ))
                    .effect(&put_into_library(target(), LibraryPosition::Bottom)),
            ]),
        Printed::OmitVariables.abilities(&[Ability::spell().effect(&mill(you(), 3))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::ParadoxShaperOmitVariables;
    const OMIT: &str = "Omit Variables";
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Omit Variables mills three cards, and one goes back under the library")
        .battlefield(P0, &[SELF, ISLAND, ISLAND, ISLAND])
        .library(P0, &[FOREST; 5])
        .library(P1, &[ISLAND, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Exile, OMIT, 1),
            ME.casts_face(OMIT, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, OMIT, 0),
            ME.has(Zone::Graveyard, FOREST, 3),
            ME.activates("Paradox Shaper", 1),
            Resolve,
            ME.has(Zone::Graveyard, FOREST, 2),
            ME.has_cards(Zone::Library, 2),
        ])];
}
