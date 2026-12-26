// Generated from the card store by `just card header`: notes go below the end marker.
//! Coronation of Chaos {2}{R}
//! Sorcery
//!
//! Up to three target creatures can't block this turn. Goad them. (Until your next turn, those
//! creatures attack each combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (unread c35a4c3c7b02, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoronationOfChaos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            goad(target()),
        ]))])
    .card();
