// Generated from the card store by `just card header`: notes go below the end marker.
//! Grisly Spectacle {2}{B}{B}
//! Instant
//!
//! Destroy target nonartifact creature. Its controller mills cards equal to that creature's power.
// End of the generated card header.
// Provisional (unread 567d74c98afd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrislySpectacle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Mill {
                player: controller_of(target()),
                count: Amount::Power(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
