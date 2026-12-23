// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethersworn Sphinx {7}{W}{U}
//! Artifact Creature — Sphinx, 4/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card with lesser mana value. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom in a random order.)
// End of the generated card header.
// Phase draft 4fe1e0d529e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherswornSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::cascade(),
    ])
    .card();
