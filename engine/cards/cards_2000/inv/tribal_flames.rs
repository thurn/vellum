// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribal Flames {1}{R}
//! Sorcery
//!
//! Domain — Tribal Flames deals X damage to any target, where X is the number of basic land types
//! among lands you control.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

const LANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[land(), yours()]));

pub static CARD: CardDef = Printed::TribalFlames
    .abilities(&[Ability::spell()
        .domain()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Distinct(Quality::BasicLandType, &LANDS_YOU_CONTROL),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tribal Flames deals 3 damage with Plains, Island, and Mountain")
            .hand(P0, &[Card::TribalFlames])
            .battlefield(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .actions(&[
                ME.casts(Card::TribalFlames),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Tribal Flames counts two Mountains as one basic land type")
            .hand(P0, &[Card::TribalFlames])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(Card::TribalFlames),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Tribal Flames counts a nonbasic land with two basic land types as two")
            .hand(P0, &[Card::TribalFlames])
            .battlefield(P0, &[Prop::NonbasicLand, Card::Mountain])
            .actions(&[
                ME.casts(Card::TribalFlames),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Tribal Flames deals 0 damage with no basic land types")
            .interaction(&[Card::SimianSpiritGuide])
            .hand(P0, &[Card::TribalFlames, Card::SimianSpiritGuide])
            .battlefield(P0, &[Card::Wastes])
            .actions(&[
                ME.casts(Card::TribalFlames),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
            ]),
    ];
}
