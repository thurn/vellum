// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Ancient Wars {2}{R}
//! Legendary Enchantment Creature — Shrine, 2/2
//!
//! First strike
//! At the beginning of your end step, you may pay {1}. When you do, Go-Shintai of Ancient Wars
//! deals X damage to target player or planeswalker, where X is the number of Shrines you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoShintaiOfAncientWars
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
            })
            .where_x(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
