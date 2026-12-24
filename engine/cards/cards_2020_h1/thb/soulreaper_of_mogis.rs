// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulreaper of Mogis {2}{B}
//! Enchantment Creature — Minotaur Shaman, 2/3
//!
//! {2}{B}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Provisional (unread 60abc9cc5e94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulreaperOfMogis
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&draw(you(), 1))])
    .card();
