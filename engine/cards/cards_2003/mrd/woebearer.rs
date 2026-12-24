// Generated from the card store by `just card header`: notes go below the end marker.
//! Woebearer {4}{B}
//! Creature — Zombie, 2/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever this creature deals combat damage to a player, you may return target creature card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 61d3ed528231, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Woebearer
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
