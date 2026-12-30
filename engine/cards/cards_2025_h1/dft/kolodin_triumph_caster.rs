// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolodin, Triumph Caster {R}{W}
//! Legendary Creature — Human Pilot, 2/3
//!
//! Mounts and Vehicles you control have haste.
//! Whenever a Mount you control enters, it becomes saddled until end of turn.
//! Whenever a Vehicle you control enters, it becomes an artifact creature until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MOUNT_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Mount),
        Filter::Whose(&Players::You),
    ])),
);
const VEHICLE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Vehicle),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KolodinTriumphCaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&MOUNT_ENTERS).effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::BecomeSaddled(that_card()),
        ))),
        Ability::triggered(&VEHICLE_ENTERS).effect(&modify(
            that_card(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
