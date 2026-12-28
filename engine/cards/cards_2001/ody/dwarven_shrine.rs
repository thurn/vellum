// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Shrine {1}{R}{R}
//! Enchantment
//!
//! Whenever a player casts a spell, this enchantment deals X damage to that player, where X is
//! twice the number of cards in all graveyards with the same name as that spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_NAMED: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::SameNameAs(&Objects::TriggeredOn),
));

pub static CARD: CardDef = Printed::DwarvenShrine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Times(2, &SAME_NAMED),
            }),
    ])
    .card();
