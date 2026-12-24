// Generated from the card store by `just card header`: notes go below the end marker.
//! Act of Aggression {3}{R/P}{R/P}
//! Instant
//!
//! ({R/P} can be paid with either {R} or 2 life.)
//! Gain control of target creature an opponent controls until end of turn. Untap that creature. It
//! gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 0a204d921a1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActOfAggression
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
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
