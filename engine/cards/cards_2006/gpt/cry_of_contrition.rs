// Generated from the card store by `just card header`: notes go below the end marker.
//! Cry of Contrition {B}
//! Sorcery
//!
//! Target player discards a card.
//! Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target
//! creature.)
//! When the creature this card haunts dies, target player discards a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGET_PLAYER: TargetSpec = TargetSpec::player();
static DISCARD_ONE: Effect = discard(target_player(), 1);

pub static CARD: CardDef = Printed::CryOfContrition
    .abilities(&[
        Ability::spell().target(&TARGET_PLAYER).effect(&DISCARD_ONE),
        Ability::haunt_spell(),
        Ability::triggered(&Trigger::HAUNTED_CREATURE_DIES)
            .in_zones(ZoneSet::EXILE)
            .target(&TARGET_PLAYER)
            .effect(&DISCARD_ONE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
