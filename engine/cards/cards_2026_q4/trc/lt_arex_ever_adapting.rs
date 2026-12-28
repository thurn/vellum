// Generated from the card store by `just card header`: notes go below the end marker.
//! Lt. Arex, Ever-Adapting {5}{G}{U}
//! Legendary Creature — Edosian Officer, */*
//!
//! Trample
//! Strange new worlds — Lt. Arex's power and toughness are each equal to the number of differently
//! named lands you control.
//! When Lt. Arex enters, draw three cards. You may put up to three land cards from your hand onto
//! the battlefield tapped.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::LtArexEverAdapting
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            )],
        }),
        when_enters(&sequence(&[
            draw(you(), 3),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(3)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Two lands of one name count once, so three names make a 3/3.
        Scenario::new("counts differently named lands")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::LtArexEverAdapting])
            .library(P0, &[Card::Mountain, Card::Forest, Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::LtArexEverAdapting),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Mountain),
                ME.done_picking(),
                ME.pt(Card::LtArexEverAdapting, 3, 3),
            ]),
    ];
}
