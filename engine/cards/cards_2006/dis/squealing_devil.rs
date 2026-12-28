// Generated from the card store by `just card header`: notes go below the end marker.
//! Squealing Devil {1}{R}
//! Creature — Devil, 2/1
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! When this creature enters, you may pay {X}. If you do, target creature gets +X/+0 until end of
//! turn.
//! When this creature enters, sacrifice it unless {B} was spent to cast it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquealingDevil
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may_pay(you(), mana("{X}")),
                if_then(
                    if_you_do(),
                    &modify(
                        target(),
                        &[Modification::pt_by(
                            &Amount::X,
                            &Amount::Fixed(0),
                            PtSigns::Plus,
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
        Ability::triggered(&Trigger::ENTERS).effect(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{B}"))),
            &sacrifice(this()),
        )),
    ])
    .card();
