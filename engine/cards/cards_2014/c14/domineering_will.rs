// Generated from the card store by `just card header`: notes go below the end marker.
//! Domineering Will {3}{U}
//! Instant
//!
//! Target player gains control of up to three target nonattacking creatures until end of turn.
//! Untap those creatures. They block this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "They block this turn if able."
static THEY_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(nth_target(1)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DomineeringWill
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Attacking),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                nth_target(1),
                &[Modification::ControlBy(&target_player())],
                Duration::EndOfTurn,
            ),
            Effect::Untap(nth_target(1)),
            change_rule(&THEY_BLOCK, Duration::EndOfTurn),
        ]))])
    .card();
