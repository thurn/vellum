// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Blessing {2}{B}
//! Enchantment
//!
//! When this enchantment enters, draw three cards.
//! Whenever you cast a spell, you lose 1 life.
//! When this enchantment becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 00e3ecc26c77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreacherousBlessing
    .abilities(&[
        when_enters(&draw(you(), 3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&lose_life(you(), 1)),
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();
