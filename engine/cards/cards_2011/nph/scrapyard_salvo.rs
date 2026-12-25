// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapyard Salvo {1}{R}{R}
//! Sorcery
//!
//! Scrapyard Salvo deals damage to target player or planeswalker equal to the number of artifact
//! cards in your graveyard.
// End of the generated card header.
// Provisional (unread 464946c9d0d1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ScrapyardSalvo
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ARTIFACT),
            )),
        })])
    .card();
