// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn Against {4}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (unread 0e8073e2470b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnAgainst
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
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
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
