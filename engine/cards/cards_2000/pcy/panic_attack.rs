// Generated from the card store by `just card header`: notes go below the end marker.
//! Panic Attack {2}{R}
//! Sorcery
//!
//! Up to three target creatures can't block this turn.
// End of the generated card header.
// Provisional (unread f1ad6782e6c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanicAttack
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
