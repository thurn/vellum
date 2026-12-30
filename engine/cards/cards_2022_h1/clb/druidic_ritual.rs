// Generated from the card store by `just card header`: notes go below the end marker.
//! Druidic Ritual {2}{G}
//! Sorcery
//!
//! You may mill three cards. Then return up to one creature card and up to one land card from your
//! graveyard to your hand. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidicRitual
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &mill(you(), 3)),
        sequence(&[
            choose_one_of_each(
                you(),
                Objects::Matching(
                    &cards_in(Zone::Graveyard, &you(), Filter::Any),
                    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                ),
                Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RITUAL: &str = Card::DruidicRitual;

    const fn cast(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[RITUAL])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast("mill three and return the milled creature and land")
            .library(
                P0,
                &[Prop::Vanilla, Card::Island, Prop::Sorcery, Card::Swamp],
            )
            .actions(&[
                ME.casts(RITUAL),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Card::Island),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        cast("cards already in the graveyard may be returned without milling")
            .graveyard(P0, &[Prop::Vanilla, Card::Island])
            .library(P0, &[Card::Swamp; 3])
            .actions(&[
                ME.casts(RITUAL),
                Resolve,
                ME.no(),
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Card::Island),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
        cast("with two cards in library nothing can be milled")
            .library(P0, &[Card::Swamp; 2])
            .actions(&[
                ME.casts(RITUAL),
                Resolve,
                ME.has_cards(Zone::Library, 2),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
