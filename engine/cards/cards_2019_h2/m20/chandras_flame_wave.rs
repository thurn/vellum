// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Flame Wave {3}{R}{R}
//! Sorcery
//!
//! Chandra's Flame Wave deals 2 damage to target player and each creature that player controls.
//! Search your library and/or graveyard for a card named Chandra, Flame's Fury, reveal it, and put
//! it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasFlameWave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Both(
                    target_player(),
                    cards_in(Zone::Battlefield, &target_player(), creature()),
                ),
                amount: Amount::Fixed(2),
            },
            Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Chandra, Flame's Fury"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ]))])
    .card();
