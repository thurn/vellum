// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlas, Sizable Stooge {2}{B/G}{B/G}
//! Legendary Creature — Human Villain, 5/4
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with power 4 or
//! greater.
// End of the generated card header.
// Provisional (unread e5be6a11e5ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ]))),
};

pub static CARD: CardDef = Printed::AtlasSizableStooge
    .keywords(Keywords::REACH)
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
