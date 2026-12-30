// Generated from the card store by `just card header`: notes go below the end marker.
//! White Plume Adventurer {2}{W}
//! Creature — Orc Cleric, 3/3
//!
//! When this creature enters, you take the initiative.
//! At the beginning of each opponent's upkeep, untap a creature you control. If you've completed a
//! dungeon, untap all creatures you control instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhitePlumeAdventurer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &if_else(
                Condition::CompletedDungeon(Players::You),
                &Effect::Untap(permanents(creature_you_control())),
                &sequence(&[
                    choose(
                        you(),
                        permanents(creature_you_control()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    Effect::Untap(those()),
                ]),
            ),
        ),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
