// Generated from the card store by `just card header`: notes go below the end marker.
//! The Stone Brain {2}
//! Legendary Artifact
//!
//! {2}, {T}, Exile The Stone Brain: Choose a card name. Search target opponent's graveyard, hand,
//! and library for up to four cards with that name and exile them. That player shuffles, then draws
//! a card for each card exiled from their hand this way. Activate only as a sorcery.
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
    found: Found::ExileCounting { from: Zone::Hand },
    either: false,
};

pub static CARD: CardDef = Printed::TheStoneBrain
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::EXILE]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                SEARCH,
                Effect::Draw {
                    player: target_player(),
                    count: Amount::ThatMany,
                },
            ])),
    ])
    .card();
