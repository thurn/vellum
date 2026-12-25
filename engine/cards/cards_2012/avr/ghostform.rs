// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostform {1}{U}
//! Sorcery
//!
//! Up to two target creatures can't be blocked this turn.
// End of the generated card header.
// Provisional (unread ce6b4be78601, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ghostform
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
