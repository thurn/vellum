// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fire Crystal {2}{R}{R}
//! Legendary Artifact
//!
//! Red spells you cast cost {1} less to cast.
//! Creatures you control have haste.
//! {4}{R}{R}, {T}: Create a token that's a copy of target creature you control. Sacrifice it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFireCrystal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::RED),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of(mana("{4}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                create_copy(you(), target()),
                delay_with(3, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
