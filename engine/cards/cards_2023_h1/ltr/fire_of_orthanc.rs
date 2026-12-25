// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire of Orthanc {3}{R}
//! Sorcery
//!
//! Destroy target artifact or land. Creatures without flying can't block this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireOfOrthanc
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
