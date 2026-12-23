// Generated from the card store by `just card header`: notes go below the end marker.
//! Paleoloth {4}{G}{G}
//! Creature — Beast, 5/5
//!
//! Whenever another creature you control with power 5 or greater enters, you may return target
//! creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 7354a03c4731: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(5),
    ])),
);

pub static CARD: CardDef = Printed::Paleoloth
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
