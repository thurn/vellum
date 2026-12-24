// Generated from the card store by `just card header`: notes go below the end marker.
//! Park Heights Maverick {2}{G}
//! Creature — Human Soldier, 2/2
//!
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! This creature can't be blocked by creatures with power 2 or less.
//! Whenever this creature deals combat damage to a player or dies, proliferate.
// End of the generated card header.
// Provisional (unread cb664a2dea4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = Effect::Proliferate;

pub static CARD: CardDef = Printed::ParkHeightsMaverick
    .abilities(&[
        Ability::DETHRONE,
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
