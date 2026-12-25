// Generated from the card store by `just card header`: notes go below the end marker.
//! Thancred Waters {4}{W}
//! Legendary Creature — Human Warrior, 3/5
//!
//! Flash
//! Royal Guard — When Thancred Waters enters, another target legendary permanent you control gains
//! indestructible for as long as you control Thancred Waters.
//! Whenever you cast a noncreature spell, Thancred Waters gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread a97626b20657, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThancredWaters
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Royal Guard")])
    .card();
