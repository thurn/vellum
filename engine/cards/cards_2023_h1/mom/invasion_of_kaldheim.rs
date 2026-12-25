// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Kaldheim {3}{R}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, exile all cards from your hand, then draw that many cards. Until the end
//! of your next turn, you may play cards exiled this way.
//!
//! Pyre of the World Tree
//! Enchantment
//!
//! Discard a land card: This enchantment deals 2 damage to any target.
//! Whenever you discard a land card, exile the top card of your library. You may play that card
//! this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_DISCARDED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::You);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfKaldheim,
    PrintedShape::InvasionOfKaldheim,
    &[
        Printed::InvasionOfKaldheim.abilities(&[
            Ability::siege(),
            when_enters(&sequence(&[
                exile(hand_of(&Players::You)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
                Effect::Draw {
                    player: Players::You,
                    count: Amount::ThatMany,
                },
            ])),
        ]),
        Printed::PyreOfTheWorldTree.abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
                Types::LAND,
            ))]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
            Ability::triggered(&LAND_DISCARDED).effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::InvasionOfKaldheim;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "it exiles the hand, draws that many, and the exiled cards may be played",
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SIEGE, Card::Forest, Card::Swamp])
            .library(P0, &[Card::Island, Card::Plains, Card::Island])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.has(Zone::Exile, Card::Swamp, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Library, Card::Island, 1),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        ];
}
