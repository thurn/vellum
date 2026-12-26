// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Tampering {2}{R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Creatures without flying can't block this turn.
// End of the generated card header.
// Provisional (unread 7cd62bfcebe7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructiveTampering
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &change_rule(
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
            &[],
        ),
    ]))])
    .card();
