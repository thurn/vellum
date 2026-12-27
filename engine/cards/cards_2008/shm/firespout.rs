// Generated from the card store by `just card header`: notes go below the end marker.
//! Firespout {2}{R/G}
//! Sorcery
//!
//! Firespout deals 3 damage to each creature without flying if {R} was spent to cast this spell and
//! 3 damage to each creature with flying if {G} was spent to cast this spell. (Do both if {R}{G}
//! was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED: Condition = Condition::SpentMana(mana("{R}"));
const GREEN: Condition = Condition::SpentMana(mana("{G}"));

const fn three_to(filter: Filter) -> Effect {
    Effect::DealDamage {
        to: Recipients::Permanents(permanents(filter)),
        amount: Amount::Fixed(3),
    }
}

pub static CARD: CardDef = Printed::Firespout
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::All(&[RED, GREEN]),
        &three_to(creature()),
        &sequence(&[
            if_then(
                RED,
                &three_to(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            if_then(
                GREEN,
                &three_to(Filter::All(&[
                    creature(),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
        ]),
    ))])
    .card();
