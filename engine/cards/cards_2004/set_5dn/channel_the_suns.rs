// Generated from the card store by `just card header`: notes go below the end marker.
//! Channel the Suns {3}{G}
//! Sorcery
//!
//! Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChannelTheSuns
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
    ]))])
    .card();
