// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonecaller Cleric {1}{B}
//! Creature — Human Cleric, 2/1
//!
//! {3}{B}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 1e98acf66551: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonecallerCleric
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
