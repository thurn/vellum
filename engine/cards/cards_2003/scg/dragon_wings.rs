// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Wings {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
//! When a creature with mana value 6 or greater enters, you may return this card from your
//! graveyard to the battlefield attached to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "When a creature with mana value 6 or greater enters".
const BIG_CREATURE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(6)),
    ])),
);

pub static CARD: CardDef = Printed::DragonWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::cycling(mana("{1}{U}")),
        Ability::triggered(&BIG_CREATURE)
            .in_graveyard()
            .effect(&may(
                you(),
                &put_onto_attached(
                    &onto_battlefield(this_card_in_graveyard()),
                    &Filter::OneOf(&Objects::TriggeredOn),
                ),
            )),
    ])
    .card();
