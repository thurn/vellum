// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Sage {3}{U}
//! Creature — Octopus, 2/3
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature enters, draw three cards, then discard two cards."
// End of the generated card header.
// Provisional (unread 91045d7e954a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidSage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[when_enters(&sequence(&[draw(you(), 3), discard(you(), 2)]))])
    .card();
