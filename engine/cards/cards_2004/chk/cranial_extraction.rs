// Generated from the card store by `just card header`: notes go below the end marker.
//! Cranial Extraction {3}{B}
//! Sorcery — Arcane
//!
//! Choose a nonland card name. Search target player's graveyard, hand, and library for all cards
//! with that name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CranialExtraction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &nonland()),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::ExileAll,
            ),
        ]))])
    .card();
