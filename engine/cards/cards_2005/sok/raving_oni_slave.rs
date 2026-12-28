// Generated from the card store by `just card header`: notes go below the end marker.
//! Raving Oni-Slave {1}{B}
//! Creature — Ogre Warrior, 3/3
//!
//! When this creature enters or leaves the battlefield, you lose 3 life if you don't control a
//! Demon.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = if_then(
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Demon),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    ),
    &lose_life(you(), 3),
);

pub static CARD: CardDef = Printed::RavingOniSlave
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).says_you(), Wording::of(1).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
