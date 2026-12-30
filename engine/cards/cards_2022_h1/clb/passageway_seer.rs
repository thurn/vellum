// Generated from the card store by `just card header`: notes go below the end marker.
//! Passageway Seer {3}{B}
//! Creature — Tiefling Warlock, 2/2
//!
//! Lifelink
//! When this creature enters, you take the initiative.
//! At the beginning of your end step, if you have the initiative, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

pub static CARD: CardDef = Printed::PassagewaySeer
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
