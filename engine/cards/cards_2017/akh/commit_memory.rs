// Generated from the card store by `just card header`: notes go below the end marker.
//! Commit {3}{U}
//! Instant
//!
//! Put target spell or nonland permanent into its owner's library second from the top.
//!
//! Memory {4}{U}{U}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Each player shuffles their hand and graveyard into their library, then draws seven cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CommitMemory,
    PrintedShape::Commit,
    &[
        Printed::Commit.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::SpellOrPermanent,
                Filter::AnyOf(&[Filter::InZone(Zone::Stack), nonland()]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::FromTop(2)))]),
        Printed::Memory
            .abilities(&[Ability::spell().effect(&sequence(&[
                shuffle_into(
                    each_player(),
                    Objects::CardsIn {
                        players: &each_player(),
                        zones: &[Zone::Hand, Zone::Graveyard],
                    },
                ),
                draw(each_player(), 7),
            ]))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
