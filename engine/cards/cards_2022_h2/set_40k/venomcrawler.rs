// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomcrawler {3}{B}
//! Artifact Creature — Demon, 2/2
//!
//! Lifelink
//! Devourer of Souls — Whenever another creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread a080b18c4348, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Venomcrawler
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Devourer of Souls")])
    .card();
