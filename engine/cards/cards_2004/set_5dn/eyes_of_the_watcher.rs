// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes of the Watcher {2}{U}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, you may pay {1}. If you do, scry 2. (Look at the
//! top two cards of your library, then put any number of them on the bottom and the rest on top in
//! any order.)
// End of the generated card header.
// Provisional (unread b7160ce406c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyesOfTheWatcher
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &scry(you(), 2)),
            ],
        )),
    ])
    .card();
