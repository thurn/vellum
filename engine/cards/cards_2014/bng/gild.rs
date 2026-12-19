// Generated from the card store by `just card header`: notes go below the end marker.
//! Gild {3}{B}
//! Sorcery
//!
//! Exile target creature. Create a Gold token. (It's an artifact with "Sacrifice this token: Add
//! one mana of any color.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::GOLD;

pub static CARD: CardDef = Printed::Gild
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &GOLD, 1),
        ]))])
    .card()
    .creating(&[&GOLD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::GOLD_TOKEN;

    const GILD: &str = Card::Gild;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gild exiles a creature, and its Gold is sacrificed for white mana")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[GILD, Prop::Artifact])
            .actions(&[
                ME.casts(GILD),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(GOLD_TOKEN, 1),
                ME.casts(Prop::Artifact),
                Resolve,
                ME.controls(Prop::Artifact, 1),
                ME.controls(GOLD_TOKEN, 0),
            ]),
        Scenario::new("Gild makes no Gold when its only target leaves")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[GILD])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(GILD),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, GILD, 1),
                ME.controls(GOLD_TOKEN, 0),
            ]),
    ];
}
