// Generated from the card store by `just card header`: notes go below the end marker.
//! The Hunger Tide Rises {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Create a 1/1 black and green Insect creature token.
//! IV — Sacrifice any number of creatures. Search your library and/or graveyard for a creature card
//! with mana value less than or equal to the number of creatures sacrificed this way and put it
//! onto the battlefield. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectTokenBg.card();

pub static CARD: CardDef = Printed::TheHungerTideRises
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&create_tokens(you(), &INSECT, 1)),
        Ability::chapter(4).effect(&sequence(&[
            choose_any_number(
                you(),
                permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::All(&[
                    creature(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::ThatMany),
                    ),
                ]),
                count: Amount::Fixed(1),
                found: Found::OntoBattlefield,
                either: true,
            },
        ])),
    ])
    .card()
    .creating(&[&INSECT]);
