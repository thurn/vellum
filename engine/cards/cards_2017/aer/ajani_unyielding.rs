// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Unyielding {4}{G}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +2: Reveal the top three cards of your library. Put all nonland permanent cards revealed this
//! way into your hand and the rest on the bottom of your library in any order.
//! −2: Exile target creature. Its controller gains life equal to its power.
//! −9: Put five +1/+1 counters on each creature you control and five loyalty counters on each other
//! planeswalker you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AjaniUnyielding
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ]),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                Effect::GainLife {
                    player: controller_of(target()),
                    amount: Amount::Power(Objects::Target(SpecIx::new(0))),
                },
            ])),
        Ability::activated(Cost::loyalty(-9)).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                5,
            ),
            add_counters(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]))),
                CounterKind::Loyalty,
                5,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::It)]),
        Wording::of(2).joined(&[Join::AndShared]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AJANI: &str = Card::AjaniUnyielding;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Every nonland permanent card revealed goes to hand")
            .battlefield(P0, &[AJANI])
            .library(P0, &[Card::SolRing, Card::Plains, Card::Millstone])
            .interaction(&[Card::SolRing, Card::Millstone])
            .actions(&[
                ME.activates(AJANI, 0),
                Resolve,
                ME.has(Zone::Hand, Card::SolRing, 1),
                ME.has(Zone::Hand, Card::Millstone, 1),
                ME.has(Zone::Hand, Card::Plains, 0),
            ]),
        Scenario::new("The ultimate counts each creature and each other planeswalker")
            .permanents(
                P0,
                &[
                    Permanent::new(AJANI).counters(CounterKind::Loyalty, 10),
                    Permanent::new(Card::AjaniValiantProtector).counters(CounterKind::Loyalty, 4),
                    Permanent::new(Card::Ornithopter),
                ],
            )
            .interaction(&[Card::AjaniValiantProtector])
            .actions(&[
                ME.activates(AJANI, 2),
                Resolve,
                ME.counters(Card::Ornithopter, CounterKind::PlusOne, 5),
                ME.counters(Card::AjaniValiantProtector, CounterKind::Loyalty, 9),
                ME.counters(AJANI, CounterKind::Loyalty, 1),
            ]),
    ];
}
