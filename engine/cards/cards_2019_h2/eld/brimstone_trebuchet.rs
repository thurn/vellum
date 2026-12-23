// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimstone Trebuchet {2}{R}
//! Artifact Creature — Wall, 1/3
//!
//! Defender, reach
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever a Knight you control enters, untap this creature.
// End of the generated card header.
// Phase draft ee2570f115b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Knight),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BrimstoneTrebuchet
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&TRIGGER_0).effect(&Effect::Untap(this())),
    ])
    .card();
