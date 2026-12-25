// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Transmogrant {1}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Put a +1/+1 counter on target nonartifact creature. That creature
//! becomes an artifact in addition to its other types.
// End of the generated card header.
// Provisional (unread 5abc9b29507f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshnodsTransmogrant
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddTypes(Types::ARTIFACT)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
