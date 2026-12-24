// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Vendetta {3}{B}
//! Sorcery
//!
//! Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards
//! with that name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Search target opponent's graveyard, hand, and library for up to four cards with that name
/// and exile them."
static SEARCH: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
    filter: Filter::Chosen(ChosenKind::CardName),
    count: Amount::Fixed(4),
    found: Found::Exile,
    either: false,
};

pub static CARD: CardDef = Printed::AncientVendetta
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            SEARCH,
        ]))])
    .card();
