// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb of Horrors Adventurer {5}{U}
//! Creature — Elf Monk, 4/4
//!
//! When this creature enters, you take the initiative.
//! Whenever you cast your second spell each turn, copy it. If you've completed a dungeon, copy that
//! spell twice instead. You may choose new targets for the copies. (A copy of a permanent spell
//! becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombOfHorrorsAdventurer
    .abilities(&[
        when_enters(&take_initiative(you())),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&if_else(
            Condition::CompletedDungeon(Players::You),
            &copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2)),
            &copy_spell(Objects::TriggeredOn),
        )),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
