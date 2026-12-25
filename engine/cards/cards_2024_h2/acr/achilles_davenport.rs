// Generated from the card store by `just card header`: notes go below the end marker.
//! Achilles Davenport {2}{U}{B}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Freerunning {U}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Other Assassins you control get +1/+1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AchillesDavenport
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Assassin),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{U}{B}"),
    )])
    .card();
