// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallic Mastery {2}{R}
//! Sorcery
//!
//! Gain control of target artifact until end of turn. Untap that artifact. It gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (unread 56afe7ba63af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetallicMastery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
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
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Artifact)),
        (1, Reference::It),
    ])])
    .card();
