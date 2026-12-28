// Generated from the card store by `just card header`: notes go below the end marker.
//! The Squadron Sinister {5}{U}{R}
//! Legendary Creature — Human Villain, 5/5
//!
//! Flying, haste
//! Other Villains you control get +2/+2 and have flying and haste.
//! Mayhem {3}{U}{R} (You may cast this card from your graveyard for {3}{U}{R} if you discarded it
//! this turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSquadronSinister
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .casting(&[CastingOption::keyed(
        CostKeyword::Mayhem,
        mana("{3}{U}{R}"),
    )])
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Villain),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
        ],
    })])
    .card();
