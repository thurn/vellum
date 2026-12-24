// Generated from the card store by `just card header`: notes go below the end marker.
//! M.O.D.O.K., Evil Intellect {3}{B}{B}
//! Legendary Artifact Creature — Villain, 3/5
//!
//! Flying
//! Whenever you draw your second card each turn, target opponent sacrifices a nontoken creature of
//! their choice.
// End of the generated card header.
// Provisional (unread 16591c885f28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MODOKEvilIntellect
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                1,
            )),
    ])
    .card();
