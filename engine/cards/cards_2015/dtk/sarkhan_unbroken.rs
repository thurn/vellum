// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan Unbroken {2}{G}{U}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 4
//!
//! +1: Draw a card, then add one mana of any color.
//! −2: Create a 4/4 red Dragon creature token with flying.
//! −8: Search your library for any number of Dragon creature cards, put them onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (unread ee5261170c56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sarkhan Unbroken
static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SarkhanUnbroken
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 1),
            add_mana_of_one_color(you(), Amount::Fixed(1)),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &DRAGON, 1)),
        Ability::activated(Cost::loyalty(-8)).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ]),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&DRAGON]);
