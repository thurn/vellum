// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibalt's Trickery {1}{R}
//! Instant
//!
//! Counter target spell. Choose 1, 2, or 3 at random. Its controller mills that many cards, then
//! exiles cards from the top of their library until they exile a nonland card with a different name
//! than that spell. They may cast that card without paying its mana cost. Then they put the exiled
//! cards on the bottom of their library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A nonland card with a different name than the targeted spell.
const ANOTHER_NAME: Filter = Filter::All(&[nonland(), Filter::Not(&Filter::SameNameAs(&target()))]);

pub static CARD: CardDef = Printed::TibaltsTrickery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::Keyword(&KeywordEffect::ChooseRandomNumber { min: 1, max: 3 }),
            Effect::Mill {
                player: its_controller(),
                count: Amount::ThatMany,
            },
            Effect::ExileUntil {
                player: its_controller(),
                matching: ExileMatch::Card {
                    filter: ANOTHER_NAME,
                    below: None,
                },
                when_found: &may_cast_free(its_controller(), those()),
            },
            put_into_library(those(), LibraryPosition::BottomRandom),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Then, Join::StopThen])
        .refers(&[
            (0, Reference::It),
            (2, Reference::That(ReferenceNoun::Spell)),
            (3, Reference::It),
            (4, Reference::That(ReferenceNoun::Card)),
            (5, Reference::It),
        ])])
    .card();
