// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireball {X}{R}
//! Sorcery
//!
//! This spell costs {1} more to cast for each target beyond the first.
//! Fireball deals X damage divided evenly, rounded down, among any number of targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fireball
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}")),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec {
                count: u8::MAX,
                optional: true,
                ..TargetSpec::any_target()
            })
            .effect(&deal_x_divided_evenly()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIREBALL: &str = Card::Fireball;
    const BEAR: &str = Prop::GreenCreature;
    const BASE: Scenario = Scenario::new("")
        .hand(P0, &[FIREBALL])
        .battlefield(P0, &[Card::Mountain; 7])
        .battlefield(
            P1,
            &[Prop::Flier, BEAR, Card::Island, Card::Island, Card::Island],
        );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Fireball divides five damage between two targets, rounded down")
            .actions(&[
                ME.casts(FIREBALL),
                ME.x(5),
                ME.target_count(2),
                ME.targets(Prop::Flier),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        BASE.titled("Fireball deals no damage when two targets share one point")
            .actions(&[
                ME.casts(FIREBALL),
                ME.x(1),
                ME.target_count(2),
                ME.targets(Prop::Flier),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                THEM.controls(Prop::Flier, 1),
            ]),
        BASE.titled("Fireball divides only among the targets still legal as it resolves")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    BEAR,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(FIREBALL),
                ME.x(4),
                ME.target_count(2),
                ME.targets(BEAR),
                ME.targets_player(THEM),
                THEM.casts(Prop::Removal),
                THEM.targets(BEAR),
                Resolve,
                THEM.life(16),
                ME.has(Zone::Hand, BEAR, 1),
            ]),
        BASE.titled("Fireball with X of zero deals no damage")
            .actions(&[
                ME.casts(FIREBALL),
                ME.x(0),
                ME.target_count(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
            ]),
        BASE.titled("Fireball may be cast with no targets")
            .actions(&[
                ME.casts(FIREBALL),
                ME.x(5),
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Graveyard, FIREBALL, 1),
                THEM.life(20),
            ]),
    ];
}
