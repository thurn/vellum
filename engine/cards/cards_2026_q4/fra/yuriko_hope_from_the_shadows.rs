// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuriko, Hope from the Shadows {U}
//! Legendary Creature — Human Ninja, 1/1
//!
//! Flash
//! When Yuriko enters, choose one —
//! • Target creature gets -X/-0 until end of turn, where X is the number of cards in your
//! graveyard.
//! • Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread e85560f10970, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YurikoHopeFromTheShadows
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::pt_by(
                        &Amount::Count(&graveyard_of(&Players::You)),
                        &Amount::Fixed(0),
                        PtSigns::MinusPlus,
                    )],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&surveil(you(), 2), &[]),
        ]))
        .where_x()])
    .card();
