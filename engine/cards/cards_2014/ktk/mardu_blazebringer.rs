// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Blazebringer {2}{R}
//! Creature — Ogre Warrior, 4/4
//!
//! When this creature attacks or blocks, sacrifice it at end of combat.
// End of the generated card header.
// Provisional (unread 265622d8e256, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::MarduBlazebringer
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
