// Generated from the card store by `just card header`: notes go below the end marker.
//! Broadcast Takeover {2}{R}{R}{R}
//! Sorcery
//!
//! Gain control of all artifacts your opponents control until end of turn. Untap them. They gain
//! haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_ARTIFACTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::BroadcastTakeover
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            THEIR_ARTIFACTS,
            &[Modification::Control],
            Duration::EndOfTurn,
        ),
        Effect::Untap(those()),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
