// Generated from the card store by `just card header`: notes go below the end marker.
//! Fyndhorn Druid {2}{G}
//! Creature — Elf Druid, 2/2
//!
//! When this creature dies, if it was blocked this turn, you gain 4 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FyndhornDruid
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Is(Objects::This, Filter::WasBlockedThisTurn))
        .effect(&gain_life(you(), 4))])
    .card();
