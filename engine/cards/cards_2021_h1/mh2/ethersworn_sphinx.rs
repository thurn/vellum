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
// Provisional (unread 4fe1e0d529e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherswornSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::cascade(),
    ])
    .card();
