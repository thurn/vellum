// Generated from the card store by `just card header`: notes go below the end marker.
//! Eaten by Spiders {2}{G}
//! Instant
//!
//! Destroy target creature with flying and all Equipment attached to that creature.
// End of the generated card header.
// Provisional (unread bfe8ab7bd069, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EatenBySpiders
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(Objects::And(
            &target(),
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&target()),
            ])),
        )))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
