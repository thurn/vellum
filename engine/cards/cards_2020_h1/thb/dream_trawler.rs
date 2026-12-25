// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Trawler {2}{W}{W}{U}{U}
//! Creature — Sphinx, 3/5
//!
//! Flying, lifelink
//! Whenever you draw a card, this creature gets +1/+0 until end of turn.
//! Whenever this creature attacks, draw a card.
//! Discard a card: This creature gains hexproof until end of turn. Tap it.
// End of the generated card header.
// Provisional (unread baba05a16935, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamTrawler
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .card();
