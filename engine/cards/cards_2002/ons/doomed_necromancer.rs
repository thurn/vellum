// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomed Necromancer {2}{B}
//! Creature — Human Cleric Mercenary, 2/2
//!
//! {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Phase draft 56e701ab848b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomedNecromancer
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
