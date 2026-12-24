// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Harvester {2}
//! Artifact Creature — Construct, 3/1
//!
//! Whenever this creature attacks, exile target card from a graveyard.
//! Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft e8594351b038: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshnodsHarvester
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::unearth(mana("{1}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
