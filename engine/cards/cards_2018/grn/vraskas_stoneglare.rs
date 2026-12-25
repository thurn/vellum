// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Stoneglare {4}{B}{G}
//! Sorcery
//!
//! Destroy target creature. You gain life equal to its toughness. You may search your library
//! and/or graveyard for a card named Vraska, Regal Gorgon, reveal it, and put it into your hand. If
//! you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread d8924de2c443, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VraskasStoneglare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
            },
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Vraska, Regal Gorgon"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
