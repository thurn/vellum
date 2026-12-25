// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Outburst {3}{R}{R}
//! Sorcery
//!
//! Chandra's Outburst deals 4 damage to target player or planeswalker.
//! Search your library and/or graveyard for a card named Chandra, Bold Pyromancer, reveal it, and
//! put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread 1bf610297200, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasOutburst
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Chandra, Bold Pyromancer"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ]))])
    .card();
