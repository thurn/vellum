// Generated from the card store by `just card header`: notes go below the end marker.
//! Grinning Demon {2}{B}{B}
//! Creature — Demon, 6/6
//!
//! At the beginning of your upkeep, you lose 2 life.
//! Morph {2}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 28e816faea2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrinningDemon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{B}{B}")))])
    .card();
