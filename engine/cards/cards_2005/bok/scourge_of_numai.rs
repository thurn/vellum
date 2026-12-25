// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Numai {3}{B}
//! Creature — Demon Spirit, 4/4
//!
//! At the beginning of your upkeep, you lose 2 life if you don't control an Ogre.
// End of the generated card header.
// Provisional (unread 5097017f6626, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfNumai
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ogre),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &lose_life(you(), 2),
        )),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();
