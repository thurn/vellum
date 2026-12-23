// Generated from the card store by `just card header`: notes go below the end marker.
//! Coliseum Behemoth {5}{G}{G}
//! Creature — Beast, 7/7
//!
//! Trample
//! When this creature enters, choose one —
//! • Destroy target artifact or enchantment.
//! • Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        ))],
    ),
    Mode::new(&draw(you(), 1), &[]),
]);

pub static CARD: CardDef = Printed::ColiseumBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();
