// Generated from the card store by `just card header`: notes go below the end marker.
//! Meat Locker {2}{U}
//! Enchantment — Room
//!
//! When you unlock this door, tap up to one target creature and put two stun counters on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Drowned Diner {3}{U}{U}
//! Enchantment — Room
//!
//! When you unlock this door, draw three cards, then discard a card.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::MeatLockerDrownedDiner,
    &halves(
        Printed::MeatLocker.abilities(&[when_unlocked(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 2),
        ]))
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))]),
        Printed::DrownedDiner.abilities(&[when_unlocked(&sequence(&[
            draw(you(), 3),
            discard(you(), 1),
        ]))]),
    ),
));
