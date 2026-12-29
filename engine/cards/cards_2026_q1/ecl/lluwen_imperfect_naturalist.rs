// Generated from the card store by `just card header`: notes go below the end marker.
//! Lluwen, Imperfect Naturalist {B/G}{B/G}
//! Legendary Creature — Elf Druid, 1/3
//!
//! When Lluwen enters, mill four cards, then you may put a creature or land card from among the
//! milled cards on top of your library.
//! {2}{B/G}{B/G}{B/G}, {T}, Discard a land card: Create a 1/1 black and green Worm creature token
//! for each land card in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

// Provisional: `just set debt` says what is left to settle.

use crate::prelude::*;

static WORM: CardDef = Token::WormToken.card();

static CREATURE_OR_LAND: Filter =
    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]);

const LANDS_IN_GRAVEYARD: Amount = Amount::Count(&cards_in(Zone::Graveyard, &Players::You, land()));

pub static CARD: CardDef = Printed::LluwenImperfectNaturalist
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(&Objects::Milled, CREATURE_OR_LAND),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::PutIntoLibrary {
                objects: those(),
                position: LibraryPosition::Top,
            },
        ])),
        Ability::activated(Cost::of(
            mana("{2}{B/G}{B/G}{B/G}"),
            &[CostPart::TAP, CostPart::discard(land())],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &WORM,
            LANDS_IN_GRAVEYARD,
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::Name)])])
    .card()
    .creating(&[&WORM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
