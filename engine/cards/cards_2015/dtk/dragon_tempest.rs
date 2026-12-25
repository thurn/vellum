// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Tempest {1}{R}
//! Enchantment
//!
//! Whenever a creature you control with flying enters, it gains haste until end of turn.
//! Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of
//! Dragons you control.
// End of the generated card header.
// Provisional (unread 7a67a4d4fe8e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DragonTempest
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_1)
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Whose(&Players::You),
                ]))),
            )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
