// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Gateway Express {1}{W}
//! Enchantment — Case
//!
//! When this Case enters, choose target creature you don't control. Each creature you control deals
//! 1 damage to that creature.
//! To solve — Three or more creatures attacked this turn. (If unsolved, solve at the beginning of
//! your end step.)
//! Solved — Creatures you control get +1/+0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseOfTheGatewayExpress
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&yours()),
            ])))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: permanents(creature_you_control()),
                to: &Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            })),
        Ability::to_solve(&Condition::Compare(
            Amount::Tally(
                Players::EachPlayer,
                Tally::CreaturesAttacked,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        })
        .solved(),
    ])
    .card();
