// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Gatekeeper {2}{R}
//! Artifact Creature — Golem, 2/3
//!
//! Whenever another creature you control enters, this creature deals 1 damage to each opponent.
//! Unearth {R} ({R}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Phase draft a3fe95eb4bdb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MoltenGatekeeper
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::unearth(mana("{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
