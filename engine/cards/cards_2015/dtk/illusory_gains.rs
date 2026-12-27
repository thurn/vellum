// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusory Gains {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! Whenever a creature an opponent controls enters, attach this Aura to that creature.
// End of the generated card header.
// Provisional (unread 708bfe2ff083, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::IllusoryGains
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(&TRIGGER_0).effect(&attach(this(), that_card())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
