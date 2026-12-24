// Generated from the card store by `just card header`: notes go below the end marker.
//! Grove of the Burnwillows
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R} or {G}. Each opponent gains 1 life.
// End of the generated card header.
// Provisional (unread 413e6da21570, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroveOfTheBurnwillows
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b01_1000,
                        amount: 1,
                    },
                ),
                gain_life(each_opponent(), 1),
            ]),
        ),
    ])
    .card();
