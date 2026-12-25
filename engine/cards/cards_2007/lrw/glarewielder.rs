// Generated from the card store by `just card header`: notes go below the end marker.
//! Glarewielder {4}{R}
//! Creature — Elemental Shaman, 3/1
//!
//! Haste
//! When this creature enters, up to two target creatures can't block this turn.
//! Evoke {1}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 32868c3efc51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glarewielder
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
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
            )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .card();
