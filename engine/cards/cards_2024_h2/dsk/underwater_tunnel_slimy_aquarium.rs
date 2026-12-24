// Generated from the card store by `just card header`: notes go below the end marker.
//! Underwater Tunnel {U}
//! Enchantment — Room
//!
//! When you unlock this door, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Slimy Aquarium {3}{U}
//! Enchantment — Room
//!
//! When you unlock this door, manifest dread, then put a +1/+1 counter on that creature.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::UnderwaterTunnelSlimyAquarium,
    &halves(
        Printed::UnderwaterTunnel.abilities(&[when_unlocked(&surveil(you(), 2))]),
        Printed::SlimyAquarium.abilities(&[when_unlocked(&sequence(&[
            manifest_dread(you()),
            add_counters(those(), CounterKind::PlusOne, 1),
        ]))]),
    ),
));
