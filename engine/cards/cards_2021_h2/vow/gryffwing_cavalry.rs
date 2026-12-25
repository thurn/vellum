// Generated from the card store by `just card header`: notes go below the end marker.
//! Gryffwing Cavalry {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Flying
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Whenever this creature attacks, you may pay {1}{W}. If you do, target attacking creature without
//! flying gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 4edf8d20addc, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GryffwingCavalry
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::TRAINING,
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{W}")),
                if_then(
                    if_you_do(),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::FLYING)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
