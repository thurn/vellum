// Generated from the card store by `just card header`: notes go below the end marker.
//! Mezzio Mugger {4}{R}
//! Creature — Lizard Rogue, 3/3
//!
//! Whenever this creature attacks, exile the top card of each player's library. You may play those
//! cards this turn, and you may spend mana as though it were mana of any color to cast those
//! spells.
//! Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MezzioMugger
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            exile(top_of_library(&each_player(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
