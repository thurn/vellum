// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk's Uprising {2}{G}
//! Enchantment
//!
//! When this enchantment enters, if you control a creature with power 4 or greater, draw a card.
//! Creatures you control have trample. (Each of those creatures can deal excess combat damage to
//! the player or planeswalker it's attacking.)
//! Whenever a creature you control with power 4 or greater enters, draw a card.
// End of the generated card header.
// Phase draft 9d785802c2ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::GarruksUprising
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
