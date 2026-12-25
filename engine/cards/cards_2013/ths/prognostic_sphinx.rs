// Generated from the card store by `just card header`: notes go below the end marker.
//! Prognostic Sphinx {3}{U}{U}
//! Creature — Sphinx, 3/5
//!
//! Flying
//! Discard a card: This creature gains hexproof until end of turn. Tap it.
//! Whenever this creature attacks, scry 3.
// End of the generated card header.
// Provisional (unread a383649f8fbc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrognosticSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
        whenever_attacks(&scry(you(), 3)),
    ])
    .card();
