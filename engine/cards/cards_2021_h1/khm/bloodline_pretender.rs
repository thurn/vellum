// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Pretender {3}
//! Artifact Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! As this creature enters, choose a creature type.
//! Whenever another creature you control of the chosen type enters, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread d1535bcab530, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Chosen(ChosenKind::CreatureType),
    ])),
);

pub static CARD: CardDef = Printed::BloodlinePretender
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
