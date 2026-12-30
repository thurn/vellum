// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenson Carthalion, Druid Exile {G}{W}
//! Legendary Creature — Human Druid, 2/2
//!
//! Whenever you cast a multicolored spell, scry 1. If that spell was all colors, create a 4/4 white
//! Angel creature token with flying and vigilance.
//! {5}, {T}: Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Jenson Carthalion, Druid Exile
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::JensonCarthalionDruidExile
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored)).effect(&sequence(
            &[
                scry(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::ColorsOf(Objects::TriggeredOn),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ),
                    &create_tokens(you(), &ANGEL, 1),
                ),
            ],
        )),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        ),
    ])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A colorless spell does not trigger Jenson")
            .battlefield(P0, &[Card::JensonCarthalionDruidExile])
            .hand(P0, &[Card::Ornithopter])
            .actions(&[ME.casts(Card::Ornithopter), stack(1), Resolve]),
        Scenario::new("A two-color spell only scries")
            .battlefield(
                P0,
                &[Card::JensonCarthalionDruidExile, Card::Forest, Card::Plains],
            )
            .hand(P0, &[Card::Watchwolf])
            .library(P0, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.casts(Card::Watchwolf),
                Resolve,
                ME.done_picking(),
                ME.controls("Angel Token", 0),
            ]),
        Scenario::new("A spell of all colors scries and makes an Angel")
            .interaction(&[Card::TransguildCourier])
            .battlefield(
                P0,
                &[
                    Card::JensonCarthalionDruidExile,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::TransguildCourier])
            .library(P0, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.casts(Card::TransguildCourier),
                Resolve,
                ME.done_picking(),
                ME.controls("Angel Token", 1),
            ]),
        Scenario::new("A countered spell of all colors still makes an Angel")
            .interaction(&[Card::TransguildCourier])
            .battlefield(
                P0,
                &[
                    Card::JensonCarthalionDruidExile,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::TransguildCourier])
            .library(P0, &[Card::Island, Card::Swamp])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(Card::TransguildCourier),
                THEM.casts(Card::Counterspell),
                Resolve,
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, Card::TransguildCourier, 1),
                ME.controls("Angel Token", 1),
            ]),
    ];
}
