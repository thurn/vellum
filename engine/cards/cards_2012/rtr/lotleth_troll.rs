// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotleth Troll {B}{G}
//! Creature — Zombie Troll, 2/1
//!
//! Trample
//! Discard a creature card: Put a +1/+1 counter on this creature.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 9fc5dd0bd36f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotlethTroll
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
