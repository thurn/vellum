// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul's Influence {2}{G}{G}
//! Enchantment
//!
//! Whenever you cast an Eldrazi creature spell with mana value 7 or greater, draw two cards.
// End of the generated card header.
// Provisional (unread 1d3b35fdb994, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Eldrazi),
            mana_value_at_least(7),
        ])
    },
);

pub static CARD: CardDef = Printed::EmrakulsInfluence
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 2))])
    .card();
