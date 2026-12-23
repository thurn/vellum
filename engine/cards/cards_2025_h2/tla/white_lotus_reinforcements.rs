// Generated from the card store by `just card header`: notes go below the end marker.
//! White Lotus Reinforcements {1}{G}{W}
//! Creature — Human Soldier Ally, 2/3
//!
//! Vigilance
//! Other Allies you control get +1/+1.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteLotusReinforcements
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Ally),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
