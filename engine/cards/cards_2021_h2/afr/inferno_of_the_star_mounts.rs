// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno of the Star Mounts {4}{R}{R}
//! Legendary Creature — Dragon, 6/6
//!
//! This spell can't be countered.
//! Flying, haste
//! {R}: Inferno of the Star Mounts gets +1/+0 until end of turn. When its power becomes 20 this
//! way, it deals 20 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoOfTheStarMounts
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            reflexive(Condition::PowerBecameThisWay(20), 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(20)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INFERNO: &str = Card::InfernoOfTheStarMounts;
    const DRAGON: &str = Card::WhiteDragon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the activation that takes its power from 19 to 20 deals 20 damage")
            .interaction(&[DRAGON])
            .permanents(
                P0,
                &[Permanent::new(INFERNO).counters(CounterKind::PlusOne, 12)],
            )
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &[DRAGON])
            .actions(&[
                ME.activates(INFERNO, 1),
                Resolve,
                ME.pt(INFERNO, 19, 18),
                THEM.controls(DRAGON, 1),
                ME.activates(INFERNO, 1),
                Resolve,
                ME.targets(DRAGON),
                ME.pt(INFERNO, 20, 18),
                Resolve,
                THEM.controls(DRAGON, 0),
            ]),
        Scenario::new("an activation that takes its power past 20 deals no damage")
            .interaction(&[DRAGON])
            .permanents(
                P0,
                &[Permanent::new(INFERNO).counters(CounterKind::PlusOne, 14)],
            )
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[DRAGON])
            .actions(&[
                ME.activates(INFERNO, 1),
                Resolve,
                ME.pt(INFERNO, 21, 20),
                stack(0),
                THEM.controls(DRAGON, 1),
            ]),
    ];
}
