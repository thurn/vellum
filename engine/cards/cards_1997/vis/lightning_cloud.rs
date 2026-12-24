// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Cloud {3}{R}
//! Enchantment
//!
//! Whenever a player casts a red spell, you may pay {R}. If you do, this enchantment deals 1 damage
//! to any target.
// End of the generated card header.
// Provisional (unread 845b94207c91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningCloud
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::RED)))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(if_you_do(), &deal_damage_to_any_target(1)),
            ])),
    ])
    .card();
