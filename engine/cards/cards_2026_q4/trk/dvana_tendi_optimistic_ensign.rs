// Generated from the card store by `just card header`: notes go below the end marker.
//! D'Vana Tendi, Optimistic Ensign {1}{G/U}{G/U}
//! Legendary Creature — Orion Scientist, 2/4
//!
//! {T}: Untap another target permanent.
//! {3}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 957d84d098e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DvanaTendiOptimisticEnsign
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&surveil(you(), 1)),
    ])
    .card();
