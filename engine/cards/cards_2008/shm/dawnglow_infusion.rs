// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnglow Infusion {X}{G/W}
//! Sorcery
//!
//! You gain X life if {G} was spent to cast this spell and X life if {W} was spent to cast this
//! spell. (Do both if {G}{W} was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// One gain of life, so that "whenever you gain life" triggers once when both colors were spent.
pub static CARD: CardDef = Printed::DawnglowInfusion
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Sum(
            &Amount::If {
                condition: &Condition::SpentMana(mana("{G}")),
                then: &Amount::X,
                otherwise: &Amount::Fixed(0),
            },
            &Amount::If {
                condition: &Condition::SpentMana(mana("{W}")),
                then: &Amount::X,
                otherwise: &Amount::Fixed(0),
            },
        ),
    })])
    .card();
