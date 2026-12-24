// Generated from the card store by `just card header`: notes go below the end marker.
//! Zof Consumption {4}{B}{B}
//! Sorcery
//!
//! Each opponent loses 4 life and you gain 4 life.
//!
//! Zof Bloodbog
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread a929ef593a33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ZofConsumption,
    PrintedShape::ZofConsumption,
    &[
        Printed::ZofConsumption.abilities(&[Ability::spell().effect(&sequence(&[
            lose_life(each_opponent(), 4),
            gain_life(you(), 4),
        ]))]),
        Printed::ZofBloodbog.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
