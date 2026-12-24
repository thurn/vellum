// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangkeeper's Familiar {1}{B}{G}{U}
//! Creature — Snake, 3/3
//!
//! Flash
//! When this creature enters, choose one —
//! • You gain 3 life and surveil 3. (Look at the top three cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! • Destroy target enchantment.
//! • Counter target creature spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&sequence(&[gain_life(you(), 3), surveil(you(), 3)]), &[]),
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
    ),
    Mode::new(
        &counter(target()),
        &[TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        )],
    ),
]);

pub static CARD: CardDef = Printed::FangkeepersFamiliar
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();
