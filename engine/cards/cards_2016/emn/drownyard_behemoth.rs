// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Behemoth {9}
//! Creature — Eldrazi Crab, 5/7
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Emerge {7}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! This creature has hexproof as long as it entered this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownyardBehemoth
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::EnteredThisTurn(Objects::This)),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .casting(&[CastingOption::emerge(
        mana("{7}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
