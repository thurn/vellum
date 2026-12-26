// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Shift {3}{R}
//! Sorcery
//!
//! Destroy target land. Up to two target creatures can't block this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicShift
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
            TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            destroy(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(nth_target(1)),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
