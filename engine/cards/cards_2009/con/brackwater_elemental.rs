// Generated from the card store by `just card header`: notes go below the end marker.
//! Brackwater Elemental {2}{U}
//! Creature — Elemental, 4/4
//!
//! When this creature attacks or blocks, sacrifice it at the beginning of the next end step.
//! Unearth {2}{U} ({2}{U}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 7fcc31afa2e3, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(4);

pub static CARD: CardDef = Printed::BrackwaterElemental
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::unearth(mana("{2}{U}"), 3),
        Ability::unearth_exile(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
