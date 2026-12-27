// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasons Past {4}{G}{G}
//! Sorcery
//!
//! Return any number of cards with different mana values from your graveyard to your hand. Put
//! Seasons Past on the bottom of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PickLimit, Quality};

pub static CARD: CardDef = Printed::SeasonsPast
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Graveyard, &you(), Filter::Any),
            count: Amount::Fixed(u8::MAX),
            limit: PickLimit::Distinct(Quality::ManaValue),
            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
        },
        return_to_hand(those()),
        put_into_library(this(), LibraryPosition::Bottom),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEASONS: &str = Card::SeasonsPast;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Seasons Past returns one card of each mana value and goes to the bottom",
            )
            .battlefield(P0, &[Card::Forest; 6])
            .hand(P0, &[SEASONS])
            .graveyard(P0, &[Card::Island, Card::Mountain, SEASONS])
            .actions(&[
                ME.casts(SEASONS),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(SEASONS),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, SEASONS, 1),
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                ME.has(Zone::Library, SEASONS, 1),
            ]),
        ];
}
