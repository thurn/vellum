// Generated from the card store by `just card header`: notes go below the end marker.
//! Hythonia the Cruel {4}{B}{B}
//! Legendary Creature — Gorgon, 4/6
//!
//! Deathtouch
//! {6}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When Hythonia becomes monstrous, destroy all non-Gorgon creatures.
// End of the generated card header.
// Provisional (unread ac13b0545439, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HythoniaTheCruel
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{6}{B}{B}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&destroy(permanents(Filter::All(
            &[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Gorgon)),
            ],
        )))),
    ])
    .card();
