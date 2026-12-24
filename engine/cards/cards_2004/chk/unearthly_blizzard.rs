// Generated from the card store by `just card header`: notes go below the end marker.
//! Unearthly Blizzard {2}{R}
//! Sorcery — Arcane
//!
//! Up to three target creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 6c7ecb3a9467, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnearthlyBlizzard
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
