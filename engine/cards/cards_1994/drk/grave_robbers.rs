// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Robbers {1}{B}{B}
//! Creature — Human Rogue, 1/1
//!
//! {B}, {T}: Exile target artifact card from a graveyard. You gain 2 life.
// End of the generated card header.
// Phase draft 27b12ac00fe3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveRobbers
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[exile(target()), gain_life(you(), 2)]))],
    )
    .card();
