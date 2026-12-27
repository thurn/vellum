// Generated from the card store by `just card header`: notes go below the end marker.
//! Numot, the Devastator {3}{U}{R}{W}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Numot deals combat damage to a player, you may pay {2}{R}. If you do, destroy up to two
//! target lands.
// End of the generated card header.
// Provisional (unread 84596738f70a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NumotTheDevastator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{R}")),
                if_then(if_you_do(), &destroy(target())),
            ])),
    ])
    .card();
