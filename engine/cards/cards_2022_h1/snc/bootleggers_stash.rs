// Generated from the card store by `just card header`: notes go below the end marker.
//! Bootleggers' Stash {5}{G}
//! Artifact
//!
//! Lands you control have "{T}: Create a Treasure token."
// End of the generated card header.
// Provisional (unread 7cc1c5feb090, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BootleggersStash
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
