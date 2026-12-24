// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Shepherd {1}{W}
//! Creature — Human Cleric, 2/1
//!
//! {W}, Exile a creature card from your graveyard: You gain 1 life.
// End of the generated card header.
// Provisional (unread 96190bceb3f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulShepherd
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .effect(&gain_life(you(), 1))])
    .card();
