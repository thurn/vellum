// Generated from the card store by `just card header`: notes go below the end marker.
//! Farmstead {W}{W}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "At the beginning of your upkeep, you may pay {W}{W}. If you do, you gain 1
//! life."
// End of the generated card header.
// Provisional (unread 42653b5daa87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Farmstead
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{W}{W}")),
            if_then(if_you_do(), &gain_life(you(), 1)),
        ])),
    ])
    .card();
