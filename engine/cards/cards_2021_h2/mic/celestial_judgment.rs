// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Judgment {4}{W}{W}
//! Sorcery
//!
//! For each different power among creatures on the battlefield, choose a creature with that power.
//! Destroy each creature not chosen this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PickLimit, Quality};

pub static CARD: CardDef = Printed::CelestialJudgment
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseCards {
            player: you(),
            among: permanents(creature()),
            count: Amount::Fixed(u8::MAX),
            limit: PickLimit::OnePerValue(Quality::Power),
            prompt: Prompt::new(Purpose::Choose),
        },
        destroy(except_those(&permanents(creature()))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JUDGMENT: &str = Card::CelestialJudgment;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one of each power is kept, a negative one and protection among them")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                    Card::HillGiant,
                    Card::CharRumbler,
                ],
            )
            .interaction(&[Card::CharRumbler, Card::BlackKnight])
            .battlefield(P1, &[Card::SavannahLions, Card::BlackKnight])
            .hand(P0, &[JUDGMENT])
            .actions(&[
                ME.casts(JUDGMENT),
                Resolve,
                ME.picks(Card::SavannahLions),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.has(Zone::Graveyard, Card::BlackKnight, 1),
                THEM.controls(Card::SavannahLions, 1),
                ME.controls(Card::HillGiant, 1),
                ME.controls(Card::CharRumbler, 1),
            ]),
        Scenario::new("a creature that isn't chosen can still regenerate")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::DrudgeSkeletons,
                    Card::LlanowarElves,
                ],
            )
            .interaction(&[Card::DrudgeSkeletons, Card::LlanowarElves])
            .hand(P0, &[JUDGMENT])
            .actions(&[
                ME.casts(JUDGMENT),
                ME.activates(Card::DrudgeSkeletons, 0),
                Resolve,
                Resolve,
                ME.picks(Card::LlanowarElves),
                ME.controls(Card::DrudgeSkeletons, 1),
                ME.controls(Card::LlanowarElves, 1),
            ]),
    ];
}
