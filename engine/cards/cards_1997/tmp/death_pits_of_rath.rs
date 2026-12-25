// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Pits of Rath {3}{B}{B}
//! Enchantment
//!
//! Whenever a creature is dealt damage, destroy it. It can't be regenerated.
// End of the generated card header.
// Provisional (unread a7070a8e2a85, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathPitsOfRath
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
        false,
    ))
    .effect(&destroy_without_regeneration(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
