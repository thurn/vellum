// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Siege Sled {6}
//! Artifact Creature — Juggernaut, 3/5
//!
//! {1}: Target artifact creature blocks this creature this turn if able.
//! {1}: Target artifact creature can't block this creature this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokSiegeSled
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
