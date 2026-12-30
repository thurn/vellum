// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladecoil Serpent {X}{6}
//! Artifact Creature — Serpent, 5/4
//!
//! When this creature enters, for each {U}{U} spent to cast it, draw a card.
//! When this creature enters, for each {B}{B} spent to cast it, each opponent discards a card.
//! When this creature enters, for each {R}{R} spent to cast it, it gets +1/+0 and gains trample and
//! haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each {C}{C} spent to cast it": half the mana of that color.
const BLUE_PAIRS: Amount = Amount::DividedBy {
    of: &Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::Blue)),
    by: 2,
};
const BLACK_PAIRS: Amount = Amount::DividedBy {
    of: &Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::Black)),
    by: 2,
};
const RED_PAIRS: Amount = Amount::DividedBy {
    of: &Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::Red)),
    by: 2,
};

pub static CARD: CardDef = Printed::BladecoilSerpent
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: BLUE_PAIRS,
        }),
        when_enters(&Effect::Discard {
            player: each_opponent(),
            count: BLACK_PAIRS,
        }),
        when_enters(&do_times(
            &RED_PAIRS,
            &modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                ],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SERPENT: &str = Card::BladecoilSerpent;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // {X}{6} with X = 0 takes all six lands, so two of each color are spent and each of the
        // three abilities does its thing once.
        Scenario::new("two blue, two black and two red buy a card, a discard and +1/+0")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SERPENT])
            .hand(P1, &[BEARS])
            .library(P0, &[BEARS, BEARS])
            .actions(&[
                ME.casts(SERPENT),
                Resolve,
                Action::order_trigger(P0, SERPENT, 0),
                Action::order_trigger(P0, SERPENT, 1),
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.pt(SERPENT, 6, 4),
            ]),
        // One mana of each color is no pair.
        Scenario::new("a single mana of a color buys nothing")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .hand(P0, &[SERPENT])
            .hand(P1, &[BEARS])
            .library(P0, &[BEARS, BEARS])
            .actions(&[
                ME.casts(SERPENT),
                Resolve,
                Action::order_trigger(P0, SERPENT, 0),
                Action::order_trigger(P0, SERPENT, 1),
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Hand, BEARS, 0),
                THEM.has(Zone::Hand, BEARS, 1),
                ME.pt(SERPENT, 5, 4),
            ]),
        // What was spent never changes (see CR 608.2h), so the card is drawn although the
        // Serpent has left in response.
        Scenario::new("the draw and the discard happen after the Serpent has left")
            .interaction(&[Card::SwordsToPlowshares])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .battlefield(P1, &[Card::Plains])
            .hand(P0, &[SERPENT])
            .hand(P1, &[Card::SwordsToPlowshares, BEARS])
            .library(P0, &[BEARS, BEARS])
            .actions(&[
                ME.casts(SERPENT),
                Resolve,
                Action::order_trigger(P0, SERPENT, 0),
                Action::order_trigger(P0, SERPENT, 1),
                THEM.casts(Card::SwordsToPlowshares),
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Exile, SERPENT, 1),
                ME.has(Zone::Hand, BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
