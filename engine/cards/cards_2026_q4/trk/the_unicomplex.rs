// Generated from the card store by `just card header`: notes go below the end marker.
//! The Unicomplex
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! When this land enters untapped, choose one —
//! • Put target creature card from your graveyard on top of your library.
//! • Surveil 1.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread 867d565f2845, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheUnicomplex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).choosing(&Modal::choose_one(&[
            Mode::new(
                &put_into_library(target(), LibraryPosition::Top),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();
