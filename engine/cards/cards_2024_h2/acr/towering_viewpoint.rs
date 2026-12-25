// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Viewpoint {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender, reach
//! Leap of Faith — {3}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 6a2af85d630a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringViewpoint
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Leap of Faith")])
    .card();
