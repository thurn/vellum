// Generated from the card store by `just card header`: notes go below the end marker.
//! Okina Nightwatch {4}{G}
//! Creature — Human Monk, 4/3
//!
//! As long as you have more cards in hand than each opponent, this creature gets +3/+3.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkinaNightwatch
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::MoreThan,
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&hand_of(&Players::You)),
            ),
        )),
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
