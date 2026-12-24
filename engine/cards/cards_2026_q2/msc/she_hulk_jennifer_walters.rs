// Generated from the card store by `just card header`: notes go below the end marker.
//! She-Hulk, Jennifer Walters {3}{R}
//! Legendary Creature — Gamma Berserker Hero, 4/4
//!
//! Trample (This creature can deal excess combat damage to the player she's attacking.)
//! {2}{R}, Sacrifice a land: Draw a card and put a +1/+1 counter on She-Hulk.
// End of the generated card header.
// Provisional (unread 7a6de2ae0ace, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheHulkJenniferWalters
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .effect(&sequence(&[
        draw(you(), 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .card();
