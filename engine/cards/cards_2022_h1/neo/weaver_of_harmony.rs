// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaver of Harmony {1}{G}
//! Enchantment Creature — Snake Druid, 2/2
//!
//! Other enchantment creatures you control get +1/+1.
//! {G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You
//! may choose new targets for the copy. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaverOfHarmony
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Weaver of Harmony can't copy a granted ability of a creature that has left",
    )
    .interaction(&[Card::HermeticStudy, Card::LightningBolt])
    .hand(P0, &[Card::HermeticStudy, Card::LightningBolt])
    .battlefield(
        P0,
        &[
            Card::WeaverOfHarmony,
            Prop::Vanilla,
            Card::Island,
            Card::Island,
            Card::Forest,
            Card::Mountain,
        ],
    )
    .actions(&[
        ME.casts(Card::HermeticStudy),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.activates_granted(Prop::Vanilla, 0),
        ME.targets_player(THEM),
        ME.casts(Card::LightningBolt),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.can_activate(Card::WeaverOfHarmony, false),
    ])];
}
