// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Albatross {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt damage to
//! this creature this turn, destroy that creature unless its controller pays 2 life. A creature
//! destroyed this way can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantAlbatross
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may_pay(you(), mana("{1}{U}")),
        if_then(
            if_you_do(),
            &for_each_object(
                permanents(Filter::All(&[
                    creature(),
                    Filter::DealtDamageToThisThisTurn,
                ])),
                &unless(
                    &destroy_without_regeneration(Objects::Each),
                    Players::ControllerOf(Objects::Each),
                    Cost::of_parts(&[CostPart::Life(2)]),
                ),
            ),
        ),
    ]))])
    .card();
