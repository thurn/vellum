// Generated from the card store by `just card header`: notes go below the end marker.
//! Unmoored Ego {1}{U}{B}
//! Sorcery
//!
//! Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards
//! with that name and exile them. That player shuffles, then draws a card for each card exiled from
//! their hand this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Search target opponent's graveyard, hand, and library for up to four cards with that name
/// and exile them."
static SEARCH: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
    filter: Filter::Chosen(ChosenKind::CardName),
    count: Amount::Fixed(4),
    found: Found::ExileCounting { from: Zone::Hand },
    either: false,
};
pub static CARD: CardDef = Printed::UnmooredEgo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            SEARCH,
            Effect::Draw {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .card();
