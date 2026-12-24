// Generated from the card store by `just card header`: notes go below the end marker.
//! Accomplished Alchemist {3}{G}
//! Creature — Elf Druid, 2/5
//!
//! {T}: Add one mana of any color.
//! {T}: Add X mana of any one color, where X is the amount of life you gained this turn.
// End of the generated card header.
// Provisional (unread 9be36b2e797b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccomplishedAlchemist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Tally(
                Players::You,
                Tally::LifeGained,
                Span::ThisTurn,
            ))],
        )
        .where_x(),
    ])
    .card();
