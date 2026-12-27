// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Caller of Beasts {4}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 4
//!
//! +1: Reveal the top five cards of your library. Put all creature cards revealed this way into
//! your hand and the rest on the bottom of your library in any order.
//! −3: You may put a green creature card from your hand onto the battlefield.
//! −7: You get an emblem with "Whenever you cast a creature spell, you may search your library for
//! a creature card, put it onto the battlefield, then shuffle."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Garruk, Caller of Beasts Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&may(
        you(),
        &search(
            you(),
            Filter::Types(Types::CREATURE),
            Found::OntoBattlefield,
        ),
    ))])],
);

pub static CARD: CardDef = Printed::GarrukCallerOfBeasts
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
