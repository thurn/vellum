// Generated from the card store by `just card header`: notes go below the end marker.
//! War Barge {4}
//! Artifact
//!
//! {3}: Target creature gains islandwalk until end of turn. When this artifact leaves the
//! battlefield this turn, destroy that creature. A creature destroyed this way can't be
//! regenerated. (A creature with islandwalk can't be blocked as long as defending player controls
//! an Island.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarBarge
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::ISLANDWALK)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::LEAVES.next_this_turn())
            .effect(&destroy_without_regeneration(carried_object())),
    ])
    .card();
