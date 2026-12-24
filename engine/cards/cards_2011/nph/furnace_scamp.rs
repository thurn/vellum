// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Scamp {R}
//! Creature — Phyrexian Beast, 1/1
//!
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, this
//! creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (unread 364c1216424e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceScamp
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &deal_damage_to(that_player(), 3)),
        ])),
    ])
    .card();
