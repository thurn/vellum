// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon Hawk {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may untap target creature.
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 659dd0064338, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeaconHawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Untap(target()))),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
