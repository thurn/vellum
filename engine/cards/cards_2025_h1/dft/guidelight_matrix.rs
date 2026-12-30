// Generated from the card store by `just card header`: notes go below the end marker.
//! Guidelight Matrix {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {2}, {T}: Target Mount you control becomes saddled until end of turn. Activate only as a
//! sorcery.
//! {2}, {T}: Target Vehicle you control becomes an artifact creature until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidelightMatrix
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::BecomeSaddled(target()),
            )))
            .as_a_sorcery(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Vehicle),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
