// Generated from the card store by `just card header`: notes go below the end marker.
//! Undermountain Adventurer {3}{G}
//! Creature — Giant Warrior, 3/4
//!
//! Vigilance
//! When this creature enters, you take the initiative.
//! {T}: Add {G}{G}. If you've completed a dungeon, add six {G} instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndermountainAdventurer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::If {
                    condition: &Condition::CompletedDungeon(Players::You),
                    then: &Amount::Fixed(6),
                    otherwise: &Amount::Fixed(2),
                },
            )],
        ),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
