// Generated from the card store by `just card header`: notes go below the end marker.
//! Overzealous Muscle {4}{B}
//! Creature — Ogre Mercenary, 5/4
//!
//! Whenever you commit a crime during your turn, this creature gains indestructible until end of
//! turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.
//! Damage and effects that say "destroy" don't destroy a creature with indestructible.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverzealousMuscle
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .triggers_while(&Condition::TurnOf(Players::You))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
