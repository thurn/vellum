// Generated from the card store by `just card header`: notes go below the end marker.
//! Nulldrifter {7}
//! Creature — Eldrazi Elemental, 4/4
//!
//! When you cast this spell, draw two cards.
//! Flying
//! Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their
//! choice.)
//! Evoke {2}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nulldrifter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&draw(you(), 2)),
        Ability::annihilator(1),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
