// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Nets {1}{W}{W}
//! Creature — Wall, 0/7
//!
//! Defender (This creature can't attack.)
//! At end of combat, exile all creatures blocked by this creature.
//! When this creature leaves the battlefield, return all cards exiled with it to the battlefield
//! under their owners' control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfNets
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &exile_linked(Objects::BlockedEarlierBy(&Objects::This)),
        ),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
