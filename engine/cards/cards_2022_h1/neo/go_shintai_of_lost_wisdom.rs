// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Lost Wisdom {1}{U}
//! Legendary Enchantment Creature — Shrine, 0/4
//!
//! Flying
//! At the beginning of your end step, you may pay {1}. When you do, target player mills X cards,
//! where X is the number of Shrines you control. (To mill a card, a player puts the top card of
//! their library into their graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoShintaiOfLostWisdom
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Count(&permanents(Filter::All(&[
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
