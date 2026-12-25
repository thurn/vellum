// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceremonial Guard {2}{R}
//! Creature — Human Soldier, 3/4
//!
//! When this creature attacks or blocks, destroy it at end of combat.
// End of the generated card header.
// Provisional (unread 2f0a36e92273, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::CeremonialGuard
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
