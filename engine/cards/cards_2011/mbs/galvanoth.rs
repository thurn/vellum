// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanoth {3}{R}{R}
//! Creature — Beast, 3/3
//!
//! At the beginning of your upkeep, you may look at the top card of your library. You may cast it
//! without paying its mana cost if it's an instant or sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_IT: Effect = sequence(&[
    look_at(you(), top_of_library(&you(), 1)),
    if_then(
        Condition::Is(those(), instant_or_sorcery()),
        &may_cast_free(you(), those()),
    ),
]);

pub static CARD: CardDef = Printed::Galvanoth
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &CAST_IT)),
    ])
    .card();
