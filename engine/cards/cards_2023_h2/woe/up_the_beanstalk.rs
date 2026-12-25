// Generated from the card store by `just card header`: notes go below the end marker.
//! Up the Beanstalk {1}{G}
//! Enchantment
//!
//! When this enchantment enters and whenever you cast a spell with mana value 5 or greater, draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_SPELL: Trigger = Trigger::casts(Players::You, mana_value_at_least(5));

pub static CARD: CardDef = Printed::UpTheBeanstalk
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&BIG_SPELL) }).effect(&draw(you(), 1)),
    ])
    .card();
