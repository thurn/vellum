// Generated from the card store by `just card header`: notes go below the end marker.
//! Lesser Gargadon {2}{R}{R}
//! Creature — Beast, 6/4
//!
//! Whenever this creature attacks or blocks, sacrifice a land.
// End of the generated card header.
// Provisional (unread d6be9dcd058d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sacrifice_chosen(you(), Filter::Types(Types::LAND), 1);

pub static CARD: CardDef = Printed::LesserGargadon
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
