// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Coliseum
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. This land deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 076d104f0903, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandColiseum
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                deal_damage_to(you(), 1),
            ]),
        ),
    ])
    .card();
