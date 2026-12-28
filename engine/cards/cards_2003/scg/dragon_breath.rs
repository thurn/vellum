// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Breath {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has haste.
//! {R}: Enchanted creature gets +1/+0 until end of turn.
//! When a creature with mana value 6 or greater enters, you may return this card from your
//! graveyard to the battlefield attached to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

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

pub static CARD: CardDef = Printed::DragonBreath
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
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
