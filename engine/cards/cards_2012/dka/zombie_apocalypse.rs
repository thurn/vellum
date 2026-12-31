// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Apocalypse {3}{B}{B}{B}
//! Sorcery
//!
//! Return all Zombie creature cards from your graveyard to the battlefield tapped, then destroy all
//! Humans.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ZombieApocalypse
    .abilities(&[Ability::spell().effect(&sequence(&[
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Zombie),
                ]),
            ))
        }),
        destroy(permanents(Filter::Subtype(Subtype::Human))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Zombie Apocalypse destroys Humans and returns Zombie creature cards")
                .interaction(&[
                    Card::BlackKnight,
                    Card::BogRaiders,
                    Card::ToxicNim,
                    Card::WhiteKnight,
                ])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::WhiteKnight,
                    ],
                )
                .hand(P0, &[Card::ZombieApocalypse])
                .graveyard(P0, &[Card::BogRaiders, Card::BogRaiders, Card::ToxicNim])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::BlackKnight, Card::BlackKnight])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::ZombieApocalypse),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::BogRaiders,
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ToxicNim,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::WhiteKnight,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::BlackKnight,
                        count: 0,
                    }),
                ]),
        ];
}
