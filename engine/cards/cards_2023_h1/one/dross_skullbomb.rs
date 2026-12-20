// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Skullbomb {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card.
//! {2}{B}, Sacrifice this artifact: Return target creature card from your graveyard to your hand.
//! Draw a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft de6bb72ae363: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossSkullbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
