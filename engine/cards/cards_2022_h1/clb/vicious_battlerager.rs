// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Battlerager {3}{B}
//! Creature — Dwarf Barbarian, 1/5
//!
//! When this creature enters, you take the initiative.
//! Spiked Retribution — Whenever this creature becomes blocked by a creature, that creature's
//! controller loses 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousBattlerager
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) })
            .effect(&lose_life(controller_of(Objects::TriggeredOn), 5)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Spiked Retribution")])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
