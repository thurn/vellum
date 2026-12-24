// Generated from the card store by `just card header`: notes go below the end marker.
//! Hijack {1}{R}{R}
//! Sorcery
//!
//! Gain control of target artifact or creature until end of turn. Untap it. It gains haste until
//! end of turn.
// End of the generated card header.
// Provisional (unread 4d03ae202e58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hijack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
