// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave of Indifference {X}{R}
//! Sorcery
//!
//! X target creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 9857d6be47aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaveOfIndifference
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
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
