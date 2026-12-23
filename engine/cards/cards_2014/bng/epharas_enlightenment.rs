// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara's Enlightenment {1}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put a +1/+1 counter on enchanted creature.
//! Enchanted creature has flying.
//! Whenever a creature you control enters, you may return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft e31612446277: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EpharasEnlightenment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
