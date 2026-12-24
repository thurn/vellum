// Generated from the card store by `just card header`: notes go below the end marker.
//! Tea, Earl Grey, Hot {2}
//! Artifact — Food
//!
//! When this artifact enters, draw a card.
//! {2}, {T}, Sacrifice this artifact: Choose one —
//! • This artifact deals 2 damage to target opponent.
//! • You gain 3 life.
// End of the generated card header.
// Provisional (unread e217ac64a42f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeaEarlGreyHot
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated_modal(
            Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &Modal::choose_one(&[
                Mode::new(
                    &deal_damage_to(target_player(), 2),
                    &[TargetSpec::opponent()],
                ),
                Mode::new(&gain_life(you(), 3), &[]),
            ]),
        ),
    ])
    .card();
