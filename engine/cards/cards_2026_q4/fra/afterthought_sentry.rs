// Generated from the card store by `just card header`: notes go below the end marker.
//! Afterthought Sentry {2}
//! Artifact Creature — Gargoyle, 2/2
//!
//! {2}: This creature gains flying until end of turn.
//! Whenever this creature attacks, exile up to one target card from a graveyard.
// End of the generated card header.
// Phase draft 610a092dc6e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AfterthoughtSentry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
    ])
    .card();
