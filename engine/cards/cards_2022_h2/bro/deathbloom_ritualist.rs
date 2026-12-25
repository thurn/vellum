// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbloom Ritualist {3}{B}{G}
//! Creature — Elf Warlock, 3/5
//!
//! {T}: Add X mana of any one color, where X is the number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread 22e9fc030117, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbloomRitualist
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )))],
    )
    .where_x()])
    .card();
