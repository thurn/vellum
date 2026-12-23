// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko's Exile {5}
//! Instant — Lesson
//!
//! Exile target artifact, creature, or enchantment. Its controller creates a Clue token. (It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::ZukosExile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT
                .union(Types::CREATURE)
                .union(Types::ENCHANTMENT),
        )))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(its_controller(), &CLUE, 1),
        ]))])
    .card()
    .creating(&[&CLUE]);
