// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottomless Pool {U}
//! Enchantment — Room
//!
//! When you unlock this door, return up to one target creature to its owner's hand.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Locker Room {4}{U}
//! Enchantment — Room
//!
//! Whenever one or more creatures you control deal combat damage to a player, draw a card.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::BottomlessPoolLockerRoom,
    &halves(
        Printed::BottomlessPool.abilities(&[when_unlocked(&return_to_hand(target()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))]),
        Printed::LockerRoom.abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours()]),
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1))]),
    ),
));
