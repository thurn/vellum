// Generated from the card store by `just card header`: notes go below the end marker.
//! Barter in Blood {2}{B}{B}
//! Sorcery
//!
//! Each player sacrifices two creatures of their choice.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarterInBlood
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(each_player(), creature(), 2))])
    .card();
