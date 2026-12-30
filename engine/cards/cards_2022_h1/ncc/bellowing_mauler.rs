// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Mauler {4}{B}
//! Creature — Ogre Warrior, 4/6
//!
//! At the beginning of your end step, each player loses 4 life unless they sacrifice a nontoken
//! creature of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_CREATURE: Filter = Filter::All(&[creature(), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::BellowingMauler
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&each_may_pay(
            each_player(),
            Cost::part(&CostPart::sacrifice(NONTOKEN_CREATURE)),
            &lose_life(Players::Unpaid, 4),
        )),
    ])
    .card();
