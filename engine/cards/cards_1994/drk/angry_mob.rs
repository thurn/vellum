// Generated from the card store by `just card header`: notes go below the end marker.
//! Angry Mob {2}{W}{W}
//! Creature — Human, 2+*/2+*
//!
//! Trample
//! During your turn, Angry Mob's power and toughness are each equal to 2 plus the number of Swamps
//! your opponents control. During turns other than yours, Angry Mob's power and toughness are each
//! 2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of Swamps your opponents control, plus 2, during your turn, and 2 during any other.
const SIZE: Amount = Amount::If {
    condition: &Condition::TurnOf(Players::You),
    then: &Amount::Plus(
        2,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ),
    otherwise: &Amount::Fixed(2),
};

pub static CARD: CardDef = Printed::AngryMob
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&SIZE, &SIZE)],
    })])
    .card();
