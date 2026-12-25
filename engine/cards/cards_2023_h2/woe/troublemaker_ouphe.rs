// Generated from the card store by `just card header`: notes go below the end marker.
//! Troublemaker Ouphe {1}{G}
//! Creature — Ouphe, 2/2
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! When this creature enters, if it was bargained, exile target artifact or enchantment an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TroublemakerOuphe
    .abilities(&[when_enters(&exile(target()))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .only_if(&Condition::Paid(CastingKind::Bargain))])
    .casting(&[CastingOption::Bargain])
    .card();
