// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Absence {1}{W}
//! Instant
//!
//! Destroy target creature or planeswalker. Its controller investigates. (They create a Clue token.
//! It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatefulAbsence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Keyword(&KeywordEffect::Investigate {
                player: controller_of(target()),
                count: 1,
                token: &crate::tokens::CLUE,
            }),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
