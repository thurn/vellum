// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Forest
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}: Add {G} or {U}. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 567b35488122, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudForest
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b01_0010,
                        amount: 1,
                    },
                ),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
