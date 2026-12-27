// Generated from the card store by `just card header`: notes go below the end marker.
//! Loathsome Catoblepas {5}{B}
//! Creature — Beast, 3/3
//!
//! {2}{G}: This creature must be blocked this turn if able.
//! When this creature dies, target creature an opponent controls gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 236d034f1309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoathsomeCatoblepas
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustBeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
