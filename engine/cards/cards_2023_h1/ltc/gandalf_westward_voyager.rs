// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Westward Voyager {3}{G}{U}
//! Legendary Creature — Avatar Wizard, 5/5
//!
//! Whenever you cast a spell with mana value 5 or greater, each opponent reveals the top card of
//! their library. If any of those cards shares a card type with that spell, copy that spell, you
//! may choose new targets for the copy, and each opponent draws a card. Otherwise, you draw a card.
//! (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const BIG: Trigger = Trigger::casts(
    Players::You,
    Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(5)),
);

pub static CARD: CardDef = Printed::GandalfWestwardVoyager
    .abilities(&[Ability::triggered(&BIG).effect(&sequence(&[
        Effect::Reveal(top_of_library(&Players::EachOpponent, 1)),
        if_else(
            exists(&matching(
                &Objects::RevealedBy(&Players::EachOpponent),
                Filter::SharesCardTypeWith(&Objects::TriggeredOn),
            )),
            &sequence(&[copy_spell(Objects::TriggeredOn), draw(each_opponent(), 1)]),
            &draw(you(), 1),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One matching reveal among two opponents copies the spell")
                .interaction(&[Card::CrawWurm])
                .seats(3)
                .hand(P0, &[Card::CrawWurm])
                .battlefield(
                    P0,
                    &[
                        Card::GandalfWestwardVoyager,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .library(P0, &[Card::Swamp, Card::Plains])
                .library(P1, &[Prop::Vanilla, Card::Plains])
                .library(P2, &[Card::Island, Card::Plains])
                .actions(&[
                    ME.casts(Card::CrawWurm),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.controls(Card::CrawWurm, 2),
                    ME.has_cards(Zone::Hand, 0),
                    Player(P1).has(Zone::Hand, Prop::Vanilla, 1),
                    Player(P2).has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
