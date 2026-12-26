// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Geyser {3}{R}{R}
//! Sorcery
//!
//! Add {R} for each tapped land your opponents control.
// End of the generated card header.
// Provisional (unread a333bc3eb10e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaGeyser
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
            Filter::Tapped,
        ]))),
    ))])
    .card();
