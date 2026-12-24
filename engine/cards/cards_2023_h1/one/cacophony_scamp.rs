// Generated from the card store by `just card header`: notes go below the end marker.
//! Cacophony Scamp {R}
//! Creature — Phyrexian Goblin Warrior, 1/1
//!
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do,
//! proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 373551d12b86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CacophonyScamp
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &Effect::Proliferate),
        ])),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
