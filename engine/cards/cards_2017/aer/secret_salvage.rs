// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Salvage {3}{B}{B}
//! Sorcery
//!
//! Exile target nonland card from your graveyard. Search your library for any number of cards with
//! the same name as that card, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d504107b2e89, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretSalvage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::Search {
                player: Players::You,
                filter: Filter::SameNameAs(&target()),
                count: Amount::Fixed(u8::MAX),
                found: Found::RevealToHand,
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
