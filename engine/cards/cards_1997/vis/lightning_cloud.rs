// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Cloud {3}{R}
//! Enchantment
//!
//! Whenever a player casts a red spell, you may pay {R}. If you do, this enchantment deals 1 damage
//! to any target.
// End of the generated card header.
// Phase draft 845b94207c91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
