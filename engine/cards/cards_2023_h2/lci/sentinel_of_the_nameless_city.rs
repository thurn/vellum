// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel of the Nameless City {2}{G}
//! Creature — Merfolk Warrior Scout, 3/4
//!
//! Vigilance
//! Whenever this creature enters or attacks, create a Map token. (It's an artifact with "{1}, {T},
//! Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::MAP;

static PAIRED_EFFECT_0: Effect = create_tokens(you(), &MAP, 1);

pub static CARD: CardDef = Printed::SentinelOfTheNamelessCity
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card()
    .creating(&[&MAP]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::MAP_TOKEN;

    const SENTINEL: &str = Card::SentinelOfTheNamelessCity;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sentinel sacrifices its Map to explore and leaves a nonland on top")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[SENTINEL])
            .library(P0, &[Prop::Artifact, Card::Forest])
            .actions(&[
                ME.casts(SENTINEL),
                Resolve,
                Resolve,
                ME.controls(MAP_TOKEN, 1),
                ME.activates(MAP_TOKEN, 0),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(SENTINEL),
                Resolve,
                ME.no(),
                ME.controls(MAP_TOKEN, 0),
                ME.tapped(Card::Forest, 4),
                ME.counters(SENTINEL, CounterKind::PlusOne, 1),
                ME.library_top(&[Prop::Artifact]),
            ]),
        Scenario::new("A tapped Map cannot be activated")
            .permanents(P0, &[Permanent::token(MAP_TOKEN).tapped()])
            .battlefield(P0, &[Card::Forest, Prop::Vanilla])
            .hand(P0, &[SENTINEL, Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
