// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Monstrosity {4}{B}
//! Creature — Horror, 4/3
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability, sacrifice it unless you discard
//! a land card.
// End of the generated card header.
// Provisional (unread 37e5bfd3381d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedMonstrosity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Types(Types::LAND))]),
        )),
    ])
    .card();
