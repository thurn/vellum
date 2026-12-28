// Generated from the card store by `just card header`: notes go below the end marker.
//! Takenuma Bleeder {2}{B}
//! Creature — Ogre Shaman, 3/3
//!
//! Whenever this creature attacks or blocks, you lose 1 life if you don't control a Demon.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLEED: Effect = if_then(
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Demon),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    ),
    &lose_life(you(), 1),
);

pub static CARD: CardDef = Printed::TakenumaBleeder
    .abilities(&[
        whenever_attacks(&BLEED),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&BLEED)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).says_you(), Wording::of(1).says_you()])
    .card();
