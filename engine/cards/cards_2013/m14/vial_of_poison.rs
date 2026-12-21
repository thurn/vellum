// Generated from the card store by `just card header`: notes go below the end marker.
//! Vial of Poison {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Target creature gains deathtouch until end of turn. (Any amount of
//! damage it deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft 870f263848a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VialOfPoison
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
