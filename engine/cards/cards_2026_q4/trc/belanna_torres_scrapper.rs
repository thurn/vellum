// Generated from the card store by `just card header`: notes go below the end marker.
//! B'Elanna Torres, Scrapper {1}{U}{R}
//! Legendary Creature — Klingon Human Artificer, 2/2
//!
//! Vigilance, trample
//! {2}, {T}: Surveil 2, then you may reveal the top card of your library. If an artifact card is
//! revealed this way, draw a card. If you don't draw a card this way, put two +1/+1 counters on
//! B'Elanna Torres.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Effect = add_counters(this(), CounterKind::PlusOne, 2);

pub static CARD: CardDef = Printed::BelannaTorresScrapper
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            surveil(you(), 2),
            may(you(), &reveal(top_of_library(&you(), 1))),
            if_else(
                Condition::All(&[
                    Condition::Did,
                    Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
                ]),
                &sequence(&[
                    draw(you(), 1),
                    if_then(Condition::Not(&Condition::Did), &COUNTERS),
                ]),
                &COUNTERS,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Declining to reveal draws nothing, so she gets the counters.
        Scenario::new("an unrevealed card gives two counters")
            .battlefield(
                P0,
                &[Card::BelannaTorresScrapper, Card::Island, Card::Island],
            )
            .library(P0, &[Card::Ornithopter, Card::Island])
            .actions(&[
                ME.activates(Card::BelannaTorresScrapper, 0),
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.picks(Card::Ornithopter),
                ME.no(),
                ME.has_cards(Zone::Hand, 0),
                ME.pt(Card::BelannaTorresScrapper, 4, 4),
            ]),
    ];
}
