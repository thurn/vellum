// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset, Enlightened Master {3}{U}{R}{W}
//! Legendary Creature — Human Monk, 3/2
//!
//! First strike, hexproof
//! Whenever Narset attacks, exile the top four cards of your library. Until end of turn, you may
//! cast noncreature spells from among those cards without paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarsetEnlightenedMaster
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HEXPROOF))
    .abilities(&[whenever_attacks(&sequence(&[
        exile(top_of_library(&you(), 4)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::FREE.spells(&noncreature()),
        ),
    ]))])
    .card();
