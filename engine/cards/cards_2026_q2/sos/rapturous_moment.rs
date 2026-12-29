// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapturous Moment {4}{U}{R}
//! Sorcery
//!
//! Draw three cards, then discard two cards. Add {U}{U}{R}{R}{R}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RapturousMoment
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        discard(you(), 2),
        add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(2)),
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)),
    ]))])
    .card();
