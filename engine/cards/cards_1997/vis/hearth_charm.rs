// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearth Charm {R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact creature.
//! • Attacking creatures get +1/+0 until end of turn.
//! • Target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread c0ef74961348, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HearthCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            )],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            )],
        ),
    ]))])
    .card();
