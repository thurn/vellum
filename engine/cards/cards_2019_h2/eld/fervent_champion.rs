// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Champion {R}
//! Creature — Human Knight, 1/1
//!
//! First strike, haste
//! Whenever this creature attacks, another target attacking Knight you control gets +1/+0 until end
//! of turn.
//! Equip abilities you activate that target this creature cost {3} less to activate.
// End of the generated card header.
// Provisional (unread 0af85aefec1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventChampion
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 3,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::OneOf(&Objects::This)),
            },
        )),
    ])
    .card();
