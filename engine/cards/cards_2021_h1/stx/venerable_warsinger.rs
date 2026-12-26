// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerable Warsinger {1}{R}{W}
//! Creature — Spirit Cleric, 3/3
//!
//! Vigilance, trample
//! Whenever this creature deals combat damage to a player, you may return target creature card with
//! mana value X or less from your graveyard to the battlefield, where X is the amount of damage
//! this creature dealt to that player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGE: Amount = Amount::Carried;

const RETURNED: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    creature(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&DAMAGE),
    ),
    yours(),
]));

pub static CARD: CardDef = Printed::VenerableWarsinger
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .target(&RETURNED)
            .effect(&may(you(), &return_to_battlefield(target()))),
    ])
    .card();
