// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Nature's Artisan {4}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 5
//!
//! +3: You gain 3 life.
//! −4: Reveal the top two cards of your library. Put all land cards from among them onto the
//! battlefield and the rest into your hand.
//! −12: Creatures you control get +5/+5 and gain trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Choose = Choose {
    count: 2,
    up_to: false,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::NissaNaturesArtisan
    .abilities(&[
        Ability::activated(Cost::loyalty(3)).effect(&gain_life(you(), 3)),
        Ability::activated(Cost::loyalty(-4)).effect(&dig_looking(
            you(),
            Amount::Fixed(2),
            Taken::ChooseRevealed(&LANDS),
            LibraryRest::Hand,
        )),
        Ability::activated(Cost::loyalty(-12)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NISSA: &str = Card::NissaNaturesArtisan;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nissa +3 gains 3 life")
            .battlefield(P0, &[NISSA])
            .actions(&[
                ME.activates(NISSA, 0),
                Resolve,
                ME.life(23),
                ME.counters(NISSA, CounterKind::Loyalty, 8),
            ]),
        Scenario::new("Nissa -4 with no lands puts both cards into hand")
            .battlefield(P0, &[NISSA])
            .library(P0, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.activates(NISSA, 1),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
            ]),
        Scenario::new("Nissa -4 with one land puts it onto battlefield and the other into hand")
            .battlefield(P0, &[NISSA])
            .library(P0, &[Card::Forest, Prop::Vanilla])
            .actions(&[
                ME.activates(NISSA, 1),
                Resolve,
                ME.controls(Card::Forest, 1),
                ME.tapped(Card::Forest, 0),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Nissa -4 with two lands puts both onto battlefield untapped")
            .battlefield(P0, &[NISSA])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.activates(NISSA, 1),
                Resolve,
                ME.controls(Card::Forest, 1),
                ME.controls(Card::Island, 1),
                ME.tapped(Card::Forest, 0),
                ME.tapped(Card::Island, 0),
            ]),
        Scenario::new("Nissa -4 with a one-card library puts the single land onto battlefield")
            .battlefield(P0, &[NISSA])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.activates(NISSA, 1),
                Resolve,
                ME.controls(Card::Forest, 1),
                ME.tapped(Card::Forest, 0),
            ]),
        Scenario::new("Nissa -12 gives creatures +5/+5 and trample until end of turn")
            .permanents(
                P0,
                &[
                    Permanent::new(NISSA).counters(CounterKind::Loyalty, 12),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .actions(&[ME.activates(NISSA, 2), Resolve, ME.pt(Prop::Vanilla, 7, 6)]),
    ];
}
