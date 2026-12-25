// Generated from the card store by `just card header`: notes go below the end marker.
//! Helitrooper {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! Flying
//! Whenever this creature attacks, another target attacking creature gains flying until end of
//! turn.
//! Equip abilities you activate that target this creature cost {2} less to activate.
// End of the generated card header.
// Provisional (unread cf01d639233f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Helitrooper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::OneOf(&Objects::This)),
            },
        )),
    ])
    .card();
