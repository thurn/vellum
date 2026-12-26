// Generated from the card store by `just card header`: notes go below the end marker.
//! Clawing Torment {B}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets -1/-1 and can't block.
//! Enchanted permanent has "At the beginning of your upkeep, you lose 1 life."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ON_A_CREATURE: Condition = Condition::Is(Objects::AttachedTo, creature());

pub static CARD: CardDef = Printed::ClawingTorment
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(ON_A_CREATURE),
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&ON_A_CREATURE)
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 1)),
    ])
    .card();
