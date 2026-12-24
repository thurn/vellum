// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Shambler {3}{R}
//! Creature — Elemental, 2/3
//!
//! Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters or leaves the battlefield, it deals 1 damage to each creature without
//! flying.
// End of the generated card header.
// Provisional (unread ee9808608ce4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = Effect::DealDamage {
    to: Recipients::Permanents(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ]))),
    amount: Amount::Fixed(1),
};

pub static CARD: CardDef = Printed::SubterraneanShambler
    .abilities(&[
        Ability::echo(mana("{3}{R}")),
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
