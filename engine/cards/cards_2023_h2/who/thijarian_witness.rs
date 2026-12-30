// Generated from the card store by `just card header`: notes go below the end marker.
//! Thijarian Witness {1}{G}
//! Creature — Alien Cleric, 0/4
//!
//! Flash
//! Bear Witness — Whenever another creature dies, if it was attacking or blocking alone, exile it
//! and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ThijarianWitness
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::Another(creature()),
    ))
    .only_if(&Condition::FoughtAlone(Objects::TriggeredOn))
    .effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        investigate(),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Bear Witness")])
    .card()
    .creating(&[&crate::tokens::CLUE]);
