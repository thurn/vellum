// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowcloak Vampire {4}{B}
//! Creature — Vampire, 4/3
//!
//! Pay 2 life: This creature gains flying until end of turn. (It can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Phase draft dd45ab42c499: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowcloakVampire
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
