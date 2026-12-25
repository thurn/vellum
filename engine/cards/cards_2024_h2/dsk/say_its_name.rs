// Generated from the card store by `just card header`: notes go below the end marker.
//! Say Its Name {1}{G}
//! Sorcery
//!
//! Mill three cards. Then you may return a creature or land card from your graveyard to your hand.
//! Exile this card and two other cards named Say Its Name from your graveyard: Search your
//! graveyard, hand, and/or library for a card named Altanak, the Thrice-Called and put it onto the
//! battlefield. If you search your library this way, shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALTANAK: Filter = Filter::Named("Altanak, the Thrice-Called");

pub static CARD: CardDef = Printed::SayItsName
    .abilities(&[
        Ability::spell()
            .joined(&[vellum_card::Join::StopThen])
            .effect(&sequence(&[
                mill(you(), 3),
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(
                            Zone::Graveyard,
                            &you(),
                            Filter::AnyOf(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Types(Types::LAND),
                            ]),
                        ),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ])),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[
                CostPart::EXILE,
                CostPart::exile_other(2, Zone::Graveyard, Filter::Named("Say Its Name")),
            ],
        ))
        .in_graveyard()
        .as_a_sorcery()
        .effect(&Effect::SearchZones {
            searcher: you(),
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: ALTANAK,
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: true,
        }),
    ])
    .card();
