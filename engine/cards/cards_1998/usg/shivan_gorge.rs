// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Gorge
//! Legendary Land
//!
//! {T}: Add {C}.
//! {2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 80927da910ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanGorge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP])).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
