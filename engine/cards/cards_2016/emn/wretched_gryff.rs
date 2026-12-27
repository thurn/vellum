// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Gryff {7}
//! Creature — Eldrazi Hippogriff, 3/4
//!
//! Emerge {5}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, draw a card.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedGryff
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&draw(you(), 1))])
    .casting(&[CastingOption::emerge(
        mana("{5}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
