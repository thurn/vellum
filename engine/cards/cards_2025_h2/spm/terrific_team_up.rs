// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrific Team-Up {3}{G}
//! Instant
//!
//! This spell costs {2} less to cast if you control a permanent with mana value 4 or greater.
//! One or two target creatures you control each get +1/+0 until end of turn. They each deal damage
//! equal to their power to target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrificTeamUp
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            mana_value_at_least(4),
            yours(),
        ])))),
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()).range(1, 2),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
            ])),
    ])
    .card();
