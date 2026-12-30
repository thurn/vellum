// Generated from the card store by `just card header`: notes go below the end marker.
//! Naya Soulbeast {6}{G}{G}
//! Creature — Beast, 0/0
//!
//! When you cast this spell, each player reveals the top card of their library. This creature
//! enters with X +1/+1 counters on it, where X is the total mana value of all cards revealed this
//! way.
//! Trample
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED_MANA_VALUE: Amount = Amount::ManaValue(Objects::RevealedBy(&Players::EachPlayer));

pub static CARD: CardDef = Printed::NayaSoulbeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&sequence(&[
                reveal(top_of_library(&each_player(), 1)),
                Effect::Keyword(&KeywordEffect::NoteNumberOnSpell(&REVEALED_MANA_VALUE)),
            ])),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::NotedOnSpell(&REVEALED_MANA_VALUE),
        ))
        .in_paragraph_before(),
    ])
    .card();
