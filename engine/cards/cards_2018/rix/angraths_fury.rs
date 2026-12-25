// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath's Fury {3}{B}{R}
//! Sorcery
//!
//! Destroy target creature. Angrath's Fury deals 3 damage to target player or planeswalker. You may
//! search your library and/or graveyard for a card named Angrath, Minotaur Pirate, reveal it, and
//! put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread 812dae4061eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AngrathsFury
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
        ])
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(3),
            },
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Angrath, Minotaur Pirate"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
