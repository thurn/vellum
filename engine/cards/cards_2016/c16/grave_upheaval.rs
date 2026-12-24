// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Upheaval {4}{B}{R}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control. It gains
//! haste.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 5ba54a4f6981: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GraveUpheaval
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                }),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
            ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
