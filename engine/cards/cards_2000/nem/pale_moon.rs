// Generated from the card store by `just card header`: notes go below the end marker.
//! Pale Moon {1}{U}
//! Instant
//!
//! Until end of turn, if a player taps a nonbasic land for mana, it produces colorless mana instead
//! of any other type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COLORLESS: ManaChange = ManaChange::ReplaceType {
    tapped: nonbasic_land(),
    to: ManaColor::Colorless,
};

pub static CARD: CardDef = Printed::PaleMoon
    .abilities(&[Ability::spell().effect(&change_mana(&COLORLESS, Duration::EndOfTurn))])
    .card();
