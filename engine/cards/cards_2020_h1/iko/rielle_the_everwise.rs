// Generated from the card store by `just card header`: notes go below the end marker.
//! Rielle, the Everwise {1}{U}{R}
//! Legendary Creature — Human Wizard, 0/3
//!
//! Rielle gets +1/+0 for each instant and sorcery card in your graveyard.
//! Whenever you discard one or more cards for the first time each turn, draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_DISCARD: Trigger = Trigger::discards(Players::You).batched();

pub static CARD: CardDef = Printed::RielleTheEverwise
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&FIRST_DISCARD)
            .first_time_each_turn()
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIELLE: &str = Card::RielleTheEverwise;
    const LOOTING: &str = Card::FaithlessLooting;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "First batched discard of two cards draws two, and a second discard that turn does not trigger",
        )
        .interaction(&[LOOTING])
        .battlefield(P0, &[RIELLE, Card::Mountain, Card::Mountain])
        .hand(P0, &[LOOTING, LOOTING, Card::Island, Card::Island])
        .library(
            P0,
            &[
                Card::Plains,
                Card::Swamp,
                Card::Plains,
                Card::Swamp,
                Card::Forest,
                Card::Forest,
            ],
        )
        .actions(&[
            ME.casts(LOOTING),
            Resolve,
            ME.picks(Card::Island),
            ME.picks(Card::Island),
            Resolve,
            ME.has_cards(Zone::Hand, 5),
            ME.casts(LOOTING),
            Resolve,
            ME.picks(Card::Forest),
            ME.picks(Card::Forest),
            ME.has_cards(Zone::Hand, 4),
            ME.pt(RIELLE, 2, 3),
        ]),
        Scenario::new("Discarding before Rielle enters uses up the first time this turn")
            .interaction(&[LOOTING])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[LOOTING, RIELLE, LOOTING, Card::Plains, Card::Plains])
            .library(P0, &[Card::Forest, Card::Swamp, Card::Forest, Card::Swamp])
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(Card::Plains),
                ME.picks(Card::Plains),
                ME.casts(RIELLE),
                Resolve,
                ME.casts(LOOTING),
                Resolve,
                ME.picks(Card::Forest),
                ME.picks(Card::Forest),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
