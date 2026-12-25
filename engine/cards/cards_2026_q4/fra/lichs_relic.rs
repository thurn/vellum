// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Relic {B}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {2}. When you do, for each opponent, destroy up to one
//! target creature or planeswalker that player controls.
//! Equipped creature gets +2/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 78443053f0b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsRelic
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )
                .for_each_opponent(),
            )
            .effect(&destroy(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
