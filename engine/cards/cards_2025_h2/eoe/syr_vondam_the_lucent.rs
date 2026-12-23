// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Vondam, the Lucent {2}{W}{B}{B}
//! Legendary Creature — Human Knight, 4/4
//!
//! Deathtouch, lifelink
//! Whenever Syr Vondam enters or attacks, other creatures you control get +1/+0 and gain deathtouch
//! until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static RALLY: Effect = modify(
    Objects::Other(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
    &[
        Modification::ModifyPt(1, 0),
        Modification::AddKeywords(Keywords::DEATHTOUCH),
    ],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::SyrVondamTheLucent
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        when_enters(&RALLY),
        whenever_attacks(&RALLY).in_paragraph_before(),
    ])
    .card();
