// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog Elemental {2}{U}
//! Creature — Elemental, 4/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature attacks or blocks, sacrifice it at end of combat.
// End of the generated card header.
// Provisional (unread 9aca4ad770bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::FogElemental
    .keywords(Keywords::FLYING)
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
