// Generated from the card store by `just card header`: notes go below the end marker.
//! Q Continuum
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! When this land enters untapped, choose one —
//! • Target creature gets +1/+1 and gains vigilance until end of turn.
//! • Surveil 1.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 9c2e3dd5feca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QContinuum
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::VIGILANCE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
